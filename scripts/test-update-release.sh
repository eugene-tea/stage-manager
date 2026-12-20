#!/bin/bash
# Live check of a real release's proof: a test build (--features update-test) of this
# checkout, signed with a Developer ID (CERT_NAME, as `make install` takes it), runs from a
# scratch folder and takes itself to be 0.0.1 for updates (STAGE_MANAGER_UPDATE_CURRENT), so
# the newest release on GitHub is newer. `ctl debug-update` then does what Install and
# Relaunch does, with nothing local: it asks GitHub, downloads the release's disk image and
# proves it as an installed release proves an update (the disk image's own signature, the
# app's Developer ID and team, Gatekeeper's word that it is notarized, a newer version), the
# helper installs it and waits for the released version's `ctl ping` answer. The script
# checks every step, and that the installed copy is the release and not the test copy: with
# one version both may answer the same, so they are told apart by Gatekeeper (the release is
# a notarized Developer ID app, the test copy is not notarized) and by the build and commit
# `ping` gives.
#
# scripts/test-update-quit.sh checks the same flow with a local fake release, signed with the
# local identity: for such a copy the update code skips the proof above (it is not strict),
# so this script refuses without a Developer ID identity in CERT_NAME (its name as
# `security find-identity -p codesigning` lists it).
#
# It installs the newest release on GitHub, never the one being made. It needs GitHub: when
# GitHub cannot be reached it says so in one line and exits with 2 (nothing was checked).
#
# Manages no app (STAGE_MANAGER_ONLY names a bundle ID nothing has), in a scratch home, no
# login item, captures off; never touches ~/Applications, the dev copy or the installed app.
# Refuses to run beside a running Stage Manager. A Developer ID copy is the installed app to
# macOS (its bundle ID and team), so it has the installed app's Accessibility and Screen
# Recording grants and no request of macOS's shows.
#
# SM_KEEP_LOGS=<dir> (off by default): before the scratch folder is removed, the scratch
# home's log files, the helper's update-result.txt if there is one, Gatekeeper's word on
# the installed copy, its `ctl ping` answer and a listing of the scratch apps folder (the
# working folder included) are copied into <dir>.
set -uo pipefail
KEEP_LOGS="${SM_KEEP_LOGS:-}"
case "$KEEP_LOGS" in "" | /*) ;; *) KEEP_LOGS="$PWD/$KEEP_LOGS" ;; esac
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# Nothing local: the check asks GitHub and the download is the release's.
unset STAGE_MANAGER_UPDATE_VERSION STAGE_MANAGER_UPDATE_DMG STAGE_MANAGER_UPDATE_AUTO STAGE_MANAGER_UPDATE_NO_ANSWER

case "${CERT_NAME:-}" in
  "Developer ID Application: "*) ;;
  "")
    echo "error: CERT_NAME is not set. This check needs a copy signed with a Developer ID" >&2
    echo "       (CERT_NAME=\"Developer ID Application: … (TEAMID)\"): a copy signed with the local" >&2
    echo "       identity skips the proof of a release (disk image, Developer ID, team," >&2
    echo "       notarization) that this script is for." >&2
    exit 1
    ;;
  *)
    echo "error: CERT_NAME does not name a Developer ID Application identity. A copy signed" >&2
    echo "       with any other identity skips the proof of a release that this script is for." >&2
    exit 1
    ;;
esac

TEST_CURRENT="0.0.1"
REPO="eugene-tea/stage-manager"
SCRATCH="$(mktemp -d /tmp/sm-update-release.XXXXXX)"
HOME_DIR="$SCRATCH/home"
APP="$SCRATCH/apps/Stage Manager.app"
BIN="$APP/Contents/MacOS/stage-manager"
WORK="$SCRATCH/apps/.Stage Manager update"
mkdir -p "$HOME_DIR" "$SCRATCH/apps"
export STAGE_MANAGER_HOME="$HOME_DIR"

PASS=0
FAIL=0
ok() { echo "  ok: $*"; PASS=$((PASS + 1)); }
bad() { echo "  FAIL: $*" >&2; FAIL=$((FAIL + 1)); }
check() { if eval "$1"; then ok "$2"; else bad "$2"; fi; }
log_text() { cat "$HOME_DIR"/*.log 2>/dev/null; }
# Whether the log holds a line matching $1. grep -c reads the whole log, so the pipe never
# ends early (grep -q stops at the first match, and under pipefail the writer's SIGPIPE
# then fails the check once enough of the log follows the line).
log_has() { [ "$(log_text | grep -c -- "$1")" -gt 0 ]; }
wait_log() { # pattern seconds
  local i
  for i in $(seq 1 $(($2 * 2))); do
    log_has "$1" && return 0
    sleep 0.5
  done
  return 1
}
ping_field() { "$BIN" ctl ping 2>/dev/null | sed -n "s/.*\"$1\":\"\{0,1\}\([^\",}]*\).*/\1/p"; }
plist_of() { /usr/libexec/PlistBuddy -c "Print :$2" "$1/Contents/Info.plist" 2>/dev/null; }
version_of() { plist_of "$1" CFBundleShortVersionString; }
app_pids() { pgrep -f "^$BIN( -psn_[^ ]*)?\$" || true; }
team_of() { codesign -dv "$1" 2>&1 | sed -n 's/^TeamIdentifier=//p'; }
notarized() { spctl -a -t exec -vv "$1" 2>&1 | grep -c "source=Notarized Developer ID" >/dev/null; }

cleanup() {
  local code=$?
  if [ -n "$(app_pids)" ]; then "$BIN" ctl quit >/dev/null 2>&1 || true; sleep 3; fi
  pkill -f "$SCRATCH/apps/" 2>/dev/null || true
  if [ -n "$KEEP_LOGS" ] && mkdir -p "$KEEP_LOGS"; then
    cp -p "$HOME_DIR"/*.log "$KEEP_LOGS"/ 2>/dev/null || true
    [ -f "$HOME_DIR/update-result.txt" ] && cp -p "$HOME_DIR/update-result.txt" "$KEEP_LOGS"/
    [ -f "$SCRATCH/spctl.txt" ] && cp -p "$SCRATCH/spctl.txt" "$KEEP_LOGS"/
    [ -f "$SCRATCH/release-ping.json" ] && cp -p "$SCRATCH/release-ping.json" "$KEEP_LOGS"/
    ls -laR "$SCRATCH/apps" >"$KEEP_LOGS/apps-listing.txt" 2>&1 || true
    echo "-- kept the logs in $KEEP_LOGS"
  fi
  rm -rf "$SCRATCH"
  exit "$code"
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP

# The installed app (the default socket) must not run beside a second copy.
for running in "$HOME/Applications/Stage Manager.app" "/Applications/Stage Manager.app" \
  "$HOME/Library/Application Support/Stage Manager Dev/Stage Manager.app"; do
  if [ -x "$running/Contents/MacOS/stage-manager" ] && env -u STAGE_MANAGER_HOME "$running/Contents/MacOS/stage-manager" ctl ping >/dev/null 2>&1; then
    echo "error: a Stage Manager is running; quit it first" >&2
    exit 1
  fi
done

# What GitHub offers now: the release the copy should install.
LATEST="$(curl -fsS --max-time 20 -H "Accept: application/vnd.github+json" "https://api.github.com/repos/$REPO/releases/latest" 2>&1)"
if [ $? -ne 0 ]; then
  echo "error: GitHub cannot be reached ($(echo "$LATEST" | tail -1)): nothing was checked" >&2
  exit 2
fi
RELEASE="$(echo "$LATEST" | sed -n 's/^ *"tag_name": *"v\([0-9][0-9.]*\)".*/\1/p' | head -1)"
if [ -z "$RELEASE" ] || [ "$(echo "$LATEST" | grep -c '"name": *"Stage-Manager.dmg"')" -eq 0 ]; then
  echo "error: GitHub's newest release has no X.Y.Z tag or no Stage-Manager.dmg: nothing was checked" >&2
  exit 1
fi

echo "-- building a test copy (--features update-test), signed with the Developer ID in CERT_NAME"
CARGO_TARGET_DIR=target/update-test nice -n 18 cargo build --release --features update-test || exit 1
SM_APP="$APP" SM_BIN=target/update-test/release/stage-manager scripts/bundle.sh app || exit 1
scripts/sign.sh "$APP" || exit 1
TEAM="$(team_of "$APP")"
TEST_BUILD="$(plist_of "$APP" CFBundleVersion)"
TEST_COMMIT="$(plist_of "$APP" StageManagerCommit)"
TEST_SUM="$(shasum -a 256 "$BIN" | cut -d' ' -f1)"
cat > "$HOME_DIR/config.toml" <<'TOML'
[app]
launch_at_login = false
check_for_updates = true
install_updates = false
TOML

echo "-- the test copy ($(version_of "$APP"), build $TEST_BUILD) installs $RELEASE from GitHub as Install and Relaunch does"
check 'codesign -dvv "$APP" 2>&1 | grep -c "^Authority=Developer ID Application: " >/dev/null && [ -n "$TEAM" ]' "the test copy is signed with a Developer ID (team $TEAM)"
check '! notarized "$APP"' "Gatekeeper does not take the test copy for notarized (so its word below tells the release from it)"
args=(open -n "$APP")
for k in "STAGE_MANAGER_HOME=$HOME_DIR" "STAGE_MANAGER_ONLY=dev.eugene.stagemanager.nothing" \
  "STAGE_MANAGER_NO_PROMPT=1" "STAGE_MANAGER_NO_CAPTURE=1" "STAGE_MANAGER_NO_LOGIN_ITEM=1" \
  "STAGE_MANAGER_TEST=1" "STAGE_MANAGER_UPDATE_CURRENT=$TEST_CURRENT" \
  "RUST_LOG=info,stage_manager=debug,mac_app_updater=debug"; do
  args+=(--env "$k")
done
"${args[@]}" || { bad "the test copy did not open"; exit 1; }
for i in $(seq 1 60); do "$BIN" ctl ping >/dev/null 2>&1 && break; sleep 0.5; done
OLD_PID="$(ping_field pid)"
check '[ -n "$OLD_PID" ] && [ "$(ping_field version)" = "$(version_of "$APP")" ]' "the test copy answers (its own version, $(version_of "$APP"))"
"$BIN" ctl debug-update >/dev/null
for i in $(seq 1 120); do
  log_has "debug-update: installing" && break
  log_has "debug-update: nothing to install" && break
  sleep 0.5
done
if log_has "debug-update: nothing to install.*Failed("; then
  echo "error: the test copy's check of GitHub failed ($(log_text | grep -- "debug-update: nothing to install" | tail -1 | sed 's/.*other=//')): nothing was checked" >&2
  exit 2
fi
if ! log_has "debug-update: installing"; then
  bad "GitHub offered nothing newer than $TEST_CURRENT (did the copy read STAGE_MANAGER_UPDATE_CURRENT?)"
  exit 1
fi
check 'log_has "debug-update: installing.*version=$RELEASE .*current=$TEST_CURRENT"' "GitHub offers $RELEASE, newer than the $TEST_CURRENT the copy takes itself to be"
check 'wait_log "this app can install updates.*\"$TEAM\".*strict=true" 30' "the copy proves an update as a release does (Developer ID, team $TEAM, strict)"
check 'wait_log "update: downloaded; verifying" 180' "the release's disk image is downloaded"
check '! log_has "the disk image comes from"' "from GitHub, not a local file"
check 'wait_log "update: the app on the disk image is verified" 120' "the disk image and the app on it are verified"
check 'wait_log "update: ready to install" 60' "the copy beside the app is verified: ready"
check 'wait_log "update: installing; quitting first" 60' "Install and Relaunch goes at once"
check 'for i in $(seq 1 60); do kill -0 "$OLD_PID" 2>/dev/null || break; sleep 0.5; done; ! kill -0 "$OLD_PID" 2>/dev/null' "the old process exited"
check 'wait_log "updater: installed" 120' "the helper installed it and the released version answered"
check 'for i in $(seq 1 60); do [ "$(ping_field version)" = "$RELEASE" ] && break; sleep 0.5; done; [ "$(ping_field version)" = "$RELEASE" ]' "ctl ping answers $RELEASE"
check 'NEW_PID="$(ping_field pid)"; [ -n "$NEW_PID" ] && [ "$NEW_PID" != "$OLD_PID" ]' "from another process"
"$BIN" ctl ping >"$SCRATCH/release-ping.json" 2>/dev/null
check '[ "$(ping_field build)" != "$TEST_BUILD" ] || [ "$(ping_field commit)" != "$TEST_COMMIT" ]' "it is not the test copy: build $(ping_field build), commit $(ping_field commit)"
check '[ "$(version_of "$APP")" = "$RELEASE" ] && [ "$(shasum -a 256 "$BIN" | cut -d" " -f1)" != "$TEST_SUM" ]' "the installed copy is $RELEASE, another executable than the test copy's"
spctl -a -t exec -vv "$APP" >"$SCRATCH/spctl.txt" 2>&1
check 'grep -c "accepted" "$SCRATCH/spctl.txt" >/dev/null && notarized "$APP"' "Gatekeeper accepts the installed copy as a notarized Developer ID app"
check '[ "$(team_of "$APP")" = "$TEAM" ]' "of the same team"
check 'codesign --verify --deep --strict "$APP" 2>/dev/null' "the installed copy's signature is whole"
check '[ ! -d "$WORK" ]' "the working folder is gone"
check '[ ! -e "$HOME_DIR/update-result.txt" ]' "no note was left"
check '! log_has "updater: not installed"' "nothing was put back"
check '! log_has "update: not installed"' "no download or proof failed"
check '! log_has "updater: stopping the new version that did not answer"' "the released version was not stopped"
check '! log_has "updater: the app could not be opened"' "no reopen by bundle ID"
"$BIN" ctl quit >/dev/null
check 'for i in $(seq 1 60); do [ -z "$(pgrep -f "$SCRATCH/apps/")" ] && break; sleep 0.5; done; [ -z "$(pgrep -f "$SCRATCH/apps/")" ]' "the released version quit; nothing is left running"

echo "-- $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]

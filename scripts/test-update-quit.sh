#!/bin/bash
# Live check of an update installed at the user's Quit (the owner's go 11-09), with a local fake
# release: a test build (--features update-test) of this checkout runs from a scratch folder,
# and a copy of it relabelled 99.0.0 sits on a local disk image (a locally signed app trusts
# its own designated requirement in test builds; STAGE_MANAGER_UPDATE_DMG). A test build
# answers `ctl ping` with its bundle's version, so the relabelled copy answers 99.0.0 as a
# real release answers its own: the helper of step 4 takes nothing else as the new version.
#
#   1. The update is readied as an automatic install, then `ctl quit` (not the user's Quit):
#      nothing is installed, no helper starts, the staged copy is left behind.
#   2. The next launch keeps that copy (automatic installs are on) and says it checks again
#      within the first minute.
#   3. Readied again from the kept copy, verified again and not downloaded, then the menu's
#      Quit (`ctl debug-menu-quit`): the helper replaces the scratch copy with 99.0.0 and
#      opens nothing.
#   4. The old version back in place, started without automatic installs: `ctl debug-update`
#      installs as Install and Relaunch does. The app quits, the helper swaps in 99.0.0,
#      opens it and waits for its `ctl ping` answer (another pid, version 99.0.0); nothing
#      is rolled back and no note is left. Then `ctl quit`, and nothing is left running.
#   5. (Only without SM_OLD_BIN.) The old version again, started with
#      STAGE_MANAGER_UPDATE_NO_ANSWER (its helper hears no `ctl ping` answer, as if the new
#      version never came up) and without automatic installs: `ctl debug-update`, the helper
#      opens 99.0.0, waits its 45 s, stops it, puts the old version back and opens it. The
#      old version answers again, takes the helper's note and says it in its own words (the
#      sentence 1.10.2's helper wrote), and leaves no note file. Then `ctl quit` with the
#      note's alert open, and nothing is left running.
#
# Manages no app (STAGE_MANAGER_ONLY names a bundle ID nothing has), in a scratch home, no
# login item; never touches ~/Applications, the dev copy or the installed app. Refuses to run
# beside a running Stage Manager. Needs the local signing identity (scripts/make-cert.sh).
# An automatic install also goes by itself once the Mac had no input for 120 s: run it while
# at the Mac (step 1 says so if that happened). macOS shows its own Accessibility request for
# the test copy (the local identity was never given access, and the copy asks for none): the
# test needs no access, and the request can be left alone or denied.
#
# SM_OLD_BIN=<binary> (off by default): the copy that runs, and updates itself with its own
# updater and helper, is bundled from that binary (a test build of an older checkout, built
# with --features update-test; a path relative to this checkout, or absolute), while the fake
# release is still this checkout's build: an old version installing a new one, as an
# installed release does. Unset, both are this checkout's build. Step 5 runs only unset: an
# older build reads no STAGE_MANAGER_UPDATE_NO_ANSWER.
#
# SM_KEEP_LOGS=<dir> (off by default): before the scratch folder is removed, the scratch
# home's log files, the helper's update-result.txt if there is one, and a listing of the
# scratch apps folder (the working folder included) are copied into <dir>.
set -uo pipefail
KEEP_LOGS="${SM_KEEP_LOGS:-}"
case "$KEEP_LOGS" in "" | /*) ;; *) KEEP_LOGS="$PWD/$KEEP_LOGS" ;; esac
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

NEW_VERSION="99.0.0"
SCRATCH="$(mktemp -d /tmp/sm-update-quit.XXXXXX)"
HOME_DIR="$SCRATCH/home"
APP="$SCRATCH/apps/Stage Manager.app"
BIN="$APP/Contents/MacOS/stage-manager"
WORK="$SCRATCH/apps/.Stage Manager update"
NEW_DIR="$SCRATCH/new"
OLD_BIN="${SM_OLD_BIN:-}"
DMG="$SCRATCH/Stage-Manager.dmg"
mkdir -p "$HOME_DIR" "$SCRATCH/apps" "$NEW_DIR"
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
log_count() { log_text | grep -c -- "$1"; }
ping_field() { "$BIN" ctl ping 2>/dev/null | sed -n "s/.*\"$1\":\"\{0,1\}\([^\",}]*\).*/\1/p"; }
version_of() { /usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$1/Contents/Info.plist" 2>/dev/null; }
app_pids() { pgrep -f "^$BIN( -psn_[^ ]*)?\$" || true; }

cleanup() {
  local code=$?
  if [ -n "$(app_pids)" ]; then "$BIN" ctl quit >/dev/null 2>&1 || true; sleep 3; fi
  pkill -f "$SCRATCH/apps/" 2>/dev/null || true
  if [ -n "$KEEP_LOGS" ] && mkdir -p "$KEEP_LOGS"; then
    cp -p "$HOME_DIR"/*.log "$KEEP_LOGS"/ 2>/dev/null || true
    [ -f "$HOME_DIR/update-result.txt" ] && cp -p "$HOME_DIR/update-result.txt" "$KEEP_LOGS"/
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

echo "-- building a test copy (--features update-test) and a fake $NEW_VERSION release"
CARGO_TARGET_DIR=target/update-test nice -n 18 cargo build --release --features update-test || exit 1
NEW_BIN=target/update-test/release/stage-manager
if [ -n "$OLD_BIN" ]; then
  [ -x "$OLD_BIN" ] || { echo "error: SM_OLD_BIN is not an executable: $OLD_BIN" >&2; exit 1; }
  echo "-- the copy that runs is bundled from $OLD_BIN; the fake release from this checkout"
fi
SM_APP="$APP" SM_BIN="${OLD_BIN:-$NEW_BIN}" scripts/bundle.sh app || exit 1
scripts/sign.sh "$APP" || exit 1
OLD_VERSION="$(version_of "$APP")"
if [ -n "$OLD_BIN" ]; then
  SM_APP="$NEW_DIR/Stage Manager.app" SM_BIN="$NEW_BIN" scripts/bundle.sh app || exit 1
else
  ditto "$APP" "$NEW_DIR/Stage Manager.app"
fi
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $NEW_VERSION" "$NEW_DIR/Stage Manager.app/Contents/Info.plist"
scripts/sign.sh "$NEW_DIR/Stage Manager.app" || exit 1
hdiutil create -quiet -volname "Stage Manager" -srcfolder "$NEW_DIR" -fs HFS+ -format UDZO -ov "$DMG" || exit 1
cat > "$HOME_DIR/config.toml" <<'TOML'
[app]
launch_at_login = false
check_for_updates = true
install_updates = true
TOML

start_app() { # [manual | no-answer]: without STAGE_MANAGER_UPDATE_AUTO (debug-update installs as
  # Install and Relaunch); no-answer also sets STAGE_MANAGER_UPDATE_NO_ANSWER (the helper hears
  # no ping answer)
  local args=(open -n "$APP")
  local k
  for k in "STAGE_MANAGER_HOME=$HOME_DIR" "STAGE_MANAGER_ONLY=dev.eugene.stagemanager.nothing" \
    "STAGE_MANAGER_NO_PROMPT=1" "STAGE_MANAGER_NO_CAPTURE=1" "STAGE_MANAGER_NO_LOGIN_ITEM=1" \
    "STAGE_MANAGER_TEST=1" "STAGE_MANAGER_UPDATE_VERSION=$NEW_VERSION" "STAGE_MANAGER_UPDATE_DMG=$DMG" \
    "RUST_LOG=info,stage_manager=debug,mac_app_updater=debug"; do
    args+=(--env "$k")
  done
  case "${1:-}" in
    manual) ;;
    no-answer) args+=(--env "STAGE_MANAGER_UPDATE_NO_ANSWER=1") ;;
    *) args+=(--env "STAGE_MANAGER_UPDATE_AUTO=1") ;;
  esac
  "${args[@]}" || return 1
  local i
  for i in $(seq 1 60); do
    "$BIN" ctl ping >/dev/null 2>&1 && return 0
    sleep 0.5
  done
  return 1
}

wait_log() { # count pattern seconds
  local i
  for i in $(seq 1 $(($3 * 2))); do
    [ "$(log_text | grep -c -- "$2")" -ge "$1" ] && return 0
    sleep 0.5
  done
  return 1
}

wait_text() { # text seconds: a line holding the text as it is (no pattern)
  local i
  for i in $(seq 1 $(($2 * 2))); do
    [ "$(log_text | grep -cF -- "$1")" -gt 0 ] && return 0
    sleep 0.5
  done
  return 1
}

wait_gone() {
  local i
  for i in $(seq 1 $(($1 * 2))); do
    [ -z "$(app_pids)" ] && return 0
    sleep 0.5
  done
  return 1
}

echo "-- 1. a quit that is not the user's (ctl quit) installs nothing"
start_app || { bad "the test copy did not start"; exit 1; }
"$BIN" ctl debug-update >/dev/null
check 'wait_log 1 "update: ready to install" 120' "the fake $NEW_VERSION is downloaded and verified"
sleep 2
if log_has "update: installing; quitting first"; then
  bad "the Mac had no input for 120 s, so the automatic install went at once: run again while at the Mac"
  exit 1
fi
"$BIN" ctl quit >/dev/null
check 'wait_gone 30' "the app quit"
check 'log_has "does not install at this quit"' "the ready update did not install at ctl quit"
check '! log_has "installer helper started"' "no installer helper started"
check '[ "$(version_of "$APP")" = "$OLD_VERSION" ]' "the copy is still $OLD_VERSION"
check '[ -d "$WORK" ]' "the staged copy is left behind"

echo "-- 2. the next launch keeps it and checks again early"
start_app || { bad "the test copy did not start again"; exit 1; }
check 'wait_log 1 "an earlier run.s downloaded update stays beside the app" 20' "the left-behind copy is kept"
check 'wait_log 1 "checking again within the first minute" 20' "an early check is owed (test runs make no automatic checks)"
check '[ -d "$WORK/Stage Manager.app" ]' "the staged copy is still there"
check '! log_has "removed a working folder"' "nothing was removed"

echo "-- 3. the user's Quit installs it, and nothing reopens"
"$BIN" ctl debug-update >/dev/null
check 'wait_log 2 "update: ready to install" 120' "ready again"
check 'log_has "the copy an earlier run staged is verified again; nothing is downloaded"' "the kept copy was verified again, not downloaded"
check '[ "$(log_text | grep -c "update: downloaded; verifying")" -eq 1 ]' "one download in all"
sleep 2
if log_has "update: installing; quitting first"; then
  bad "the Mac had no input for 120 s, so the automatic install went at once: run again while at the Mac"
  exit 1
fi
"$BIN" ctl debug-menu-quit >/dev/null
check 'wait_gone 30' "the app quit"
check 'log_has "installing at the user.s Quit"' "the user's Quit installs the update"
check 'wait_log 1 "updater: installed" 120' "the helper installed it"
check '[ "$(version_of "$APP")" = "$NEW_VERSION" ]' "the copy is now $NEW_VERSION"
check '[ ! -d "$WORK" ]' "the working folder is gone"
sleep 3
check '[ -z "$(app_pids)" ]' "nothing reopened"
check '! log_has "updater: the app could not be opened"' "no reopen by bundle ID"

echo "-- 4. the old version again, Install and Relaunch: the new version opens and answers"
rm -rf "$APP"
SM_APP="$APP" SM_BIN="${OLD_BIN:-$NEW_BIN}" scripts/bundle.sh app || exit 1
scripts/sign.sh "$APP" || exit 1
check '[ "$(version_of "$APP")" = "$OLD_VERSION" ]' "the copy is $OLD_VERSION again"
start_app manual || { bad "the old copy did not start"; exit 1; }
OLD_PID="$(ping_field pid)"
check '[ -n "$OLD_PID" ] && [ "$(ping_field version)" = "$OLD_VERSION" ]' "the old copy answers ($OLD_VERSION)"
"$BIN" ctl debug-update >/dev/null
check 'wait_log 1 "update: installing; quitting first" 120' "Install and Relaunch goes at once"
check 'for i in $(seq 1 60); do kill -0 "$OLD_PID" 2>/dev/null || break; sleep 0.5; done; ! kill -0 "$OLD_PID" 2>/dev/null' "the old process exited"
check 'wait_log 2 "updater: installed" 120' "the helper installed it and the new version answered it"
check 'for i in $(seq 1 60); do [ "$(ping_field version)" = "$NEW_VERSION" ] && break; sleep 0.5; done; [ "$(ping_field version)" = "$NEW_VERSION" ]' "ctl ping answers $NEW_VERSION"
check 'NEW_PID="$(ping_field pid)"; [ -n "$NEW_PID" ] && [ "$NEW_PID" != "$OLD_PID" ]' "from another pid than the old one"
check '[ "$(version_of "$APP")" = "$NEW_VERSION" ]' "the copy is now $NEW_VERSION"
check '[ ! -d "$WORK" ]' "the working folder is gone"
check '[ ! -e "$HOME_DIR/update-result.txt" ]' "no note was left"
check '! log_has "updater: not installed"' "nothing was rolled back"
check '! log_has "updater: the exchange stopped part way"' "no exchange stopped part way"
check '! log_has "updater: the app did not quit"' "the old app quit in time"
check '! log_has "updater: stopping the new version that did not answer"' "the new version was not stopped"
check '! log_has "updater: the app could not be opened"' "no reopen by bundle ID"
"$BIN" ctl quit >/dev/null
check 'wait_gone 30' "the new version quit"
check 'for i in $(seq 1 20); do [ -z "$(pgrep -f "$SCRATCH/apps/")" ] && break; sleep 0.5; done; [ -z "$(pgrep -f "$SCRATCH/apps/")" ]' "nothing is left running"

if [ -z "$OLD_BIN" ]; then
  echo "-- 5. the old version again, and a new version that never answers: the old one comes back and says so"
  rm -rf "$APP"
  SM_APP="$APP" SM_BIN="$NEW_BIN" scripts/bundle.sh app || exit 1
  scripts/sign.sh "$APP" || exit 1
  check '[ "$(version_of "$APP")" = "$OLD_VERSION" ]' "the copy is $OLD_VERSION again"
  INSTALLING="$(log_count "update: installing; quitting first")"
  STOPPED="$(log_count "updater: stopping the new version that did not answer")"
  start_app no-answer || { bad "the old copy did not start"; exit 1; }
  OLD_PID="$(ping_field pid)"
  check '[ -n "$OLD_PID" ] && [ "$(ping_field version)" = "$OLD_VERSION" ]' "the old copy answers ($OLD_VERSION)"
  "$BIN" ctl debug-update >/dev/null
  check 'wait_log $((INSTALLING + 1)) "update: installing; quitting first" 120' "Install and Relaunch goes at once"
  check 'for i in $(seq 1 60); do kill -0 "$OLD_PID" 2>/dev/null || break; sleep 0.5; done; ! kill -0 "$OLD_PID" 2>/dev/null' "the old process exited"
  check 'wait_log $((STOPPED + 1)) "updater: stopping the new version that did not answer" 120' "the helper stopped $NEW_VERSION after its wait"
  check 'wait_log 1 "updater: not installed; the old version is back" 60' "not installed; the old version is back"
  check '[ "$(version_of "$APP")" = "$OLD_VERSION" ]' "the copy is $OLD_VERSION again"
  check '[ ! -d "$WORK" ]' "the working folder is gone"
  check 'for i in $(seq 1 60); do [ "$(ping_field version)" = "$OLD_VERSION" ] && break; sleep 0.5; done; [ "$(ping_field version)" = "$OLD_VERSION" ]' "ctl ping answers $OLD_VERSION"
  check 'BACK_PID="$(ping_field pid)"; [ -n "$BACK_PID" ] && [ "$BACK_PID" != "$OLD_PID" ]' "from a new process (the helper opened it)"
  check "wait_text 'update: Stage Manager $NEW_VERSION could not be installed (the new version did not answer within 45 s), so you still have $OLD_VERSION.' 30" "the app said the note in its own words"
  check '[ ! -e "$HOME_DIR/update-result.txt" ]' "the app took the note (no note file is left)"
  # The note's alert is an ordinary window (src/ui/alert.rs: no modal loop): ctl quit ends
  # the app with it open.
  "$BIN" ctl quit >/dev/null
  check 'wait_gone 30' "the old version quit with the note's alert open"
  check 'for i in $(seq 1 20); do [ -z "$(pgrep -f "$SCRATCH/apps/")" ] && break; sleep 0.5; done; [ -z "$(pgrep -f "$SCRATCH/apps/")" ]' "nothing is left running"
fi

echo "-- $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]

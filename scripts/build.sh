#!/bin/bash
# Builds the release program for one architecture or both (`make build`, `make release`):
#   ARCH unset or empty  the host's: cargo build --release  -> target/release/stage-manager
#   ARCH=arm64           the Apple silicon half             -> target/aarch64-apple-darwin/release/stage-manager
#   ARCH=x86_64          the Intel half (Rosetta runs it)   -> target/x86_64-apple-darwin/release/stage-manager
#   ARCH=universal       both halves joined with lipo       -> target/universal/release/stage-manager
# Arguments go to each cargo build (--locked, --features probes). The program built has its
# architectures checked (`lipo -archs`): a half missing fails the build. A universal build
# also joins the two halves' debug files into one stage-manager.dSYM beside the program, when
# cargo wrote one per half (split-debuginfo = "packed").
#   scripts/build.sh --path   prints the program's path for ARCH and builds nothing.
# The oldest macOS of every build is in .cargo/config.toml (MACOSX_DEPLOYMENT_TARGET).
set -euo pipefail
cd "$(dirname "$0")/.."

ARCH="${ARCH:-}"
case "$ARCH" in
  "") TRIPLES=(); BIN="target/release/stage-manager"; WANT="$(uname -m)" ;;
  arm64) TRIPLES=(aarch64-apple-darwin); BIN="target/aarch64-apple-darwin/release/stage-manager"; WANT="arm64" ;;
  x86_64) TRIPLES=(x86_64-apple-darwin); BIN="target/x86_64-apple-darwin/release/stage-manager"; WANT="x86_64" ;;
  universal) TRIPLES=(aarch64-apple-darwin x86_64-apple-darwin); BIN="target/universal/release/stage-manager"; WANT="arm64 x86_64" ;;
  *) echo "error: ARCH must be empty (the host's), arm64, x86_64 or universal, got: $ARCH" >&2; exit 2 ;;
esac

if [ "${1:-}" = "--path" ]; then
  echo "$BIN"
  exit 0
fi

if [ "${#TRIPLES[@]}" = 0 ]; then
  nice -n 18 cargo build --release "$@"
else
  for triple in "${TRIPLES[@]}"; do
    nice -n 18 cargo build --release --target "$triple" "$@"
  done
fi

if [ "$ARCH" = universal ]; then
  OUT="$(dirname "$BIN")"
  mkdir -p "$OUT"
  ARM="target/aarch64-apple-darwin/release/stage-manager"
  INTEL="target/x86_64-apple-darwin/release/stage-manager"
  lipo -create "$ARM" "$INTEL" -output "$BIN"
  # The debug files: one .dSYM whose DWARF holds both halves, as Xcode writes for a
  # universal app (each half's UUID matches its half of the program).
  rm -rf "$BIN.dSYM"
  # cargo's stage-manager.dSYM is a link to deps/stage_manager-<hash>.dSYM, its DWARF file
  # named after that. Prints nothing when cargo wrote no .dSYM (split-debuginfo not "packed",
  # as on a Mac or a CI runner without that setting): a missing folder must not stop the build.
  dwarf_of() {
    local dir="$1.dSYM/Contents/Resources/DWARF"
    [ -d "$dir" ] || return 0
    find -L "$dir" -type f -print -quit
  }
  ARM_DWARF="$(dwarf_of "$ARM")"
  INTEL_DWARF="$(dwarf_of "$INTEL")"
  if [ -n "$ARM_DWARF" ] && [ -n "$INTEL_DWARF" ]; then
    cp -RL "$ARM.dSYM" "$BIN.dSYM"
    rm -f "$BIN.dSYM/Contents/Resources/DWARF/"*
    cp -RL "$INTEL.dSYM/Contents/Resources/Relocations/." "$BIN.dSYM/Contents/Resources/Relocations/" 2>/dev/null || true
    lipo -create "$ARM_DWARF" "$INTEL_DWARF" -output "$BIN.dSYM/Contents/Resources/DWARF/stage-manager"
    if [ "$(dwarfdump --uuid "$BIN" | awk '{print $2}')" = "$(dwarfdump --uuid "$BIN.dSYM" | awk '{print $2}')" ]; then
      echo "Debug files: $BIN.dSYM"
    else
      rm -rf "$BIN.dSYM"
      echo "warning: a half's .dSYM is not from this build; no debug files beside $BIN" >&2
    fi
  else
    echo "No debug files: cargo wrote no .dSYM for a half (split-debuginfo is not \"packed\")"
  fi
fi

HAVE="$(lipo -archs "$BIN")"
for arch in $WANT; do
  case " $HAVE " in
    *" $arch "*) ;;
    *) echo "error: $BIN has no $arch half (lipo -archs: $HAVE)" >&2; exit 1 ;;
  esac
done
echo "Built $BIN ($HAVE)"

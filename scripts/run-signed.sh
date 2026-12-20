#!/bin/bash
# Cargo's runner for the x86_64 target (.cargo/config.toml, `[target.x86_64-apple-darwin]`):
# signs the program ad hoc when it has no signature, then runs it. The linker signs an arm64
# program ad hoc and leaves an x86_64 one unsigned, so the tests that check the program's own
# signature (platform::code_sign, platform::ctl) would find none; signed, the Intel test
# program proves what the arm64 one does. Used for `cargo test` and `cargo run` of that target,
# natively on an Intel Mac and under Rosetta.
set -euo pipefail
program="$1"
if ! codesign -d "$program" 2>/dev/null; then
  codesign -s - "$program"
fi
exec "$@"

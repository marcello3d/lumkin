#!/bin/zsh
# Builds the plain simulator, one build at a time across all copies, then runs it with the given words: ./b.sh ways
cd "$(dirname "$0")"; L=$HOME/github/cardputer/wip/land/out/build.lock
until mkdir $L 2>/dev/null; do if [ -n "$(find $L -maxdepth 0 -mmin +6 2>/dev/null)" ]; then rmdir $L 2>/dev/null; fi; sleep 1; done
trap 'rmdir $L 2>/dev/null' EXIT INT TERM
cargo build --profile look -p lumkin-sim --target-dir target/plain 2>&1 | grep -E '^(error|warning)|-->|^  *\| .*[\^-]' | head -40
if [ ${pipestatus[1]} -ne 0 ]; then echo "BUILD FAILED"; exit 1; fi
rmdir $L 2>/dev/null; trap - EXIT INT TERM
[ $# -gt 0 ] && ./target/plain/look/lumkin-sim "$@"

#!/bin/sh
# Runs one heavy job when the Mac is free: turn.sh COMMAND. Shares its turn-taking with the speed work's helpers.
L=$HOME/github/cardputer/wip/pdfast/mac.lock; for i in $(seq 1 1200); do mkdir $L 2>/dev/null && { H=1; break; }; sleep 0.4; done; [ "$H" = 1 ] || { echo "still busy"; exit 1; }
trap 'rmdir $L' EXIT INT TERM; "$@"

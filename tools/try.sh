#!/bin/sh
# Installs what is in the project now, without new backups, and times it: try.sh LABEL. Stops if anything goes wrong.
cd "$(dirname "$0")/.."; NOBACKUP=1 ./tools/deploy.sh > device/try.log 2>&1; grep -q "Hash of data verified" device/try.log || { echo "NOT INSTALLED"; grep -vE "^ *\|?$" device/try.log | tail -25; exit 1; }
grep stack: device/try.log; tools/py/env/bin/python tools/bench.py "$@"

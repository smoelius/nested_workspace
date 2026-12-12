#! /bin/bash

# set -x
set -euo pipefail

if [[ $# -ne 3 ]]; then
    echo "$0: expect three arguments: 'root', 'left', and 'right'" >&2
    exit 1
fi

ROOT="$1"
LEFT="$2"
RIGHT="$3"

find "$ROOT" -name "*$LEFT*" -type f |
while read X; do
    Y="$(echo "$X" | sed "s,$LEFT,$RIGHT,")"
    meld "$X" "$Y"
done

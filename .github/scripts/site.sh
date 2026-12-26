#!/bin/bash
# site.sh OUTDIR : collects the HTML reports; the newest one is the front page. Used by the pages workflow (spec 007).
set -euo pipefail
mkdir -p "$1"; out=$(realpath "$1"); cd "$(dirname "$(readlink -f "$0")")/../../DOCS/releases"
cp v*.html "$out/"; cp "$(ls v*.html | sort -V | tail -n 1)" "$out/index.html"

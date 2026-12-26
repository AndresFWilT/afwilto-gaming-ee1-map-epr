#!/bin/bash
# package.sh TAG OUTDIR : makes the ZIP of the map and the release notes. Used by the release workflow (spec 007).
set -euo pipefail
tag=$1; mkdir -p "$2"; out=$(realpath "$2"); version=${tag#v}; repo=${GITHUB_REPOSITORY:-OWNER/REPO}
cd "$(dirname "$(readlink -f "$0")")/../.."
grep -qE "^## \[${version//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" CHANGELOG.md || { echo "CHANGELOG.md has no dated section for $version" >&2; exit 1; }
{
  echo "**Install:** close the game and extract the ZIP into \`Data/Random Map Scripts\` of The Art of Conquest. Full steps in the [README](https://github.com/$repo/blob/$tag/README.md)."
  echo
  awk -v h="## [$version]" 'index($0,h)==1{on=1;next} /^## \[/{on=0} on' CHANGELOG.md | sed "s#](DOCS/#](https://github.com/$repo/blob/$tag/DOCS/#g"
} > "$out/notes.md"
cd map; rm -f "$out/earth-planet-randomizer-$tag.zip"
python3 -m zipfile -c "$out/earth-planet-randomizer-$tag.zip" "Earth planet randomizer.rmv" "Earth planet randomizer"

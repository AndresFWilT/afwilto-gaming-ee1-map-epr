# 012 - Tools in Rust, and a download with only the map
Status: Implemented | Type: tools | Target: v2.0.0, before the release

## Owner's definition (2026-12-26)
1. The scripts are written in Rust instead of Python, even if Rust has to be installed.
2. Being in the repository is fine, but a person who only wants to play the map should not download them.

## Situation before
- `tools/report.py` and `tools/preview.py` (now removed) were Python only because it already came with the Steam Deck.
- The ZIP of each release already has only what a player needs. The button "Code, Download ZIP" and the "Source
  code" files that GitHub adds to a release do bring everything: about 11 MB, almost all pictures of the reports.

## Decision
1. One Rust program in `tools/` replaces both scripts, with the same commands: `capture`, `build`, `check`, `preview`.
2. The Python scripts that drive the test copies of the game (outside the repository) move to the same program.
3. `.gitattributes` marks `tools`, `DOCS` and `.github` as `export-ignore`, so GitHub leaves them out of its ZIPs.
   A `git clone` still brings everything, for whoever wants to work on the map.
4. The README sends players to the ZIP of the release.
5. Rust is installed only for the user, in the home folder, without changing SteamOS.

## Acceptance criteria
- [x] The Rust program builds the v1.1.0 report byte by byte the same as the published one.
- [x] It counts the same land, islands and ore as the Python version on the same pictures.
- [x] No Python is left in the repository.
- [x] The ZIPs that GitHub makes have only the map, the README and the changelog.

## Added on 2026-12-26
The measures on minimaps written in Python during v2.1.0 are now commands of the same program: `sea`, `around` and
`lone`. Their results are the same as the Python ones on the 150 minimaps of v2.0.0 and v2.1.0.

## Tools for any map, moved out (2026-12-26)
Owner's definition: not every map lives here, so the tools that any map can use move to a private repository, and
the ones that only test this map stay.
- Moved: `click`, `sweep`, `land`, `sea`, `around`, `lone`, now a program called `ee1`.
- Stay: `capture`, `build`, `check`, `preview`, `table`. `capture` calls `ee1` for the camera flights.
- This repository still builds and runs `build` and `check` without the private one. It keeps its own short copy of
  the minimap reading (`land.rs`).

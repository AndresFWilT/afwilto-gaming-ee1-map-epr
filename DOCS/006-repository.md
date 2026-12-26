# 006 - Repository, versions and publishing
Status: Implemented | Target: v1.1.0

## Requirements
1. The work folder is versioned with git and published on GitHub.
2. The repository has a changelog, clear versions and a README with installation steps.
3. Definitions live in `DOCS`, in English.
4. The map is our own script. It uses the original game as a reference and does not redistribute it.
5. Every version comes with screenshots of the test matches, so the owner can see the result and approve the
   version more easily. They live in `DOCS/screenshots/<version>/`, with a page that says which map size and
   number of players each one shows, including the matches that did not go well.

## Rules that follow from 4
- Map files are written from scratch. Original scripts are only called by name with `#include`.
- No game files, and no v1.0.0 script, are committed: v1.0.0 was derived from an original file.

## Versions
- `MAJOR`: new gameplay features. `MINOR`: fixes that change the generated map. `PATCH`: texts and small corrections.

## Acceptance criteria
- [ ] No file carries text from the original scripts.
- [ ] Following only the README, the map installs and appears in the game's map list.
- [ ] The version has its screenshots page, and the owner approved the version after seeing it.

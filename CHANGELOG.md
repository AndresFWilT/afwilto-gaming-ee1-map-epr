# Changelog

Versions follow the rules in [DOCS/006](DOCS/006-repository.md).

## [1.1.0] - 2026-12-26
Results: [HTML report](DOCS/releases/v1.1.0.html) (download it and open it in a browser) |
[screenshots page](DOCS/screenshots/v1.1.0/README.md)

### Fixed
- With many players the map was a ring of small continents around a central lake. Players now share one
  solid continent (spec 001).
### Added
- A tool that plays the test matches, takes the pictures and builds the report (spec 008).
### Changed
- All map files were written from scratch. The original game scripts are only called by name.
- Tiny maps have their own settings, so forests and islands still fit with 8 players.

## [1.0.0] - 2026-12-25
First version, only for private testing. It is not in this repository because it was derived from an original
game file.
### Added
- A continent surrounded by ocean, small islands, and three climates in one map.

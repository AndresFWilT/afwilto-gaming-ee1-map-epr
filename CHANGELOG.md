# Changelog

Versions follow the rules in [DOCS/006](DOCS/006-repository.md).

## [2.1.0] - 2026-12-26
Results: [HTML report](DOCS/releases/v2.1.0.html) (download it and open it in a browser) |
[screenshots page](DOCS/screenshots/v2.1.0/README.md)

### Added
- Rivers in half of the matches: narrow channels that come in from the sea and run between the lands. Most can be crossed
  on foot; in one of ten matches with rivers they cut the way completely. Ships can sail on them (spec 005).
- Lakes: with 2 or 3 players, a continent can have a lake inside (spec 010).
### Changed
- With 2 or 3 players and no rivers, the land is now one big continent or up to three big lands. The ring of small
  lands is a rarity, 5 % of those matches (spec 010).
- There is water all around the edge of the map in almost every match, so ships can sail around the world (spec 005).
- The recipe that joins everything with long strips of land, like a net, is a rarity: about 2.5 % of the matches
  (spec 005).
- On Tiny and Small maps the island to fight for is optional: it often becomes part of the continent (spec 003).
### Known problems
- 6 of 75 test matches still have long thin strips of land. Ships can sail around the land in all six.
- In 1 of 75 test matches the sea is cut: Medium, 7 players.
- In 1 of 3 test matches on Tiny with 2 players there is no snow and there are no mountains inland.
- 3 of the 62 test matches on Medium or bigger maps have no separate island with resources.
- On Medium maps with many players, a player can rarely start on a small island without gold, iron or stone. Seen in
  one match of a later test, not in the 75 of the report.

## [2.0.0] - 2026-12-26
Results: [HTML report](DOCS/releases/v2.0.0.html) (download it and open it in a browser) |
[screenshots page](DOCS/screenshots/v2.0.0/README.md)

### Added
- Mountains: large ranges and separate peaks, small and large (spec 004).
- A few islands to fight for, about one for every two players, with resources (spec 003).
- Continents that change every match: one, two or more, with irregular coasts, several climates inside the same
  land and mountains also inland. A player may start alone on an island that has the resources (spec 010).
- One file of settings for each map size, in the folder `Sizes` (spec 011).
- The report tool flies the camera over some matches and counts the ore of the islands (spec 008).
- Recommended players for each map size, taken from the manual of the game (spec 009).
### Known problems
- With 2 or 3 players the lands often stand around open sea or a lake (17 of 75 test matches, 13 of them with 2 or 3
  players).
- In about a third of the matches the mountains are mostly on the coasts.
- On Huge and Gigantic maps many lands are round and have one climate.
### Changed
- Trees belong to the climate they stand on, also where a forest crosses a border (spec 002).
- Animals are only goats and horses, the two the game uses in every climate (spec 002).
- The three climates are shared out more evenly.
- On Tiny maps every player starts with one gold and one iron mine nearby instead of two, to leave room.
- Tiny and Small maps have lower mountains and fewer islands, so bases and islands fit.
- The test tools are written in Rust, and the downloads have only what a player needs (spec 012).
### Fixed
- Resources no longer have a patch of another climate's ground around them (spec 002).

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

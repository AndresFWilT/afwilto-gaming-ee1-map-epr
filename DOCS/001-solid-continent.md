# 001 - Solid continent with many players
Status: Implemented | Type: fix | Target: v1.1.0 | Comes before every v2 feature

## Problem
With 8 players, a mini continent appears around each player and a lake fills the centre. The map looks like
a donut instead of something solid. Reported on Tiny and Gigantic; reproduced on Tiny and Medium.

## Cause
v1.0.0 places players on a ring far from the centre and places no land in the centre.

## Requirements
From v2.0.0, requirement 1 is replaced by spec 010: a match can have one continent, two or more.

1. With any number of players from 2 to 8, the players share one solid continent.
2. The centre of the map is land, not a lake.
3. The continent is still mostly surrounded by ocean, and small islands still exist.
4. It holds for every map size, from Tiny to Gigantic.

## Acceptance criteria
- [x] 8 players on Tiny, Medium and Gigantic: no central lake.
- [x] 2 and 4 players on Medium: one continent.
- [x] 2, 4 and 5 players on Gigantic: one continent.
- [x] Each case is generated at least 3 times, because every match is random.
- Evidence: [screenshots of v1.1.0](screenshots/v1.1.0/README.md)
- [ ] The owner confirms it in the real game. (Released before this at the owner's request.)

## Out of scope
Trees, island resources, mountains and rivers.

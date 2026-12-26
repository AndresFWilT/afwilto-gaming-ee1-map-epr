# 009 - Players per map size
Status: Implemented | Applies to every version from v2.0.0

## Problem
Tests spent effort on matches that can never work by design, such as 8 players on a Tiny map.

## What the game was designed for
From the manual of the game, page 28. It says each size "was designed to be optimal for a certain number of
players, but the numbers shown are only suggestions".

| Size | The manual says |
|---|---|
| Tiny | Good with just 2 players |
| Small | Up to 4 players |
| Medium | 6 to 8 players; fewer than 6 will find it spacious |
| Large | Best with 8 players |
| Huge | 8 players have ample time to build up |
| Gigantic | Colossal even with the maximum number of players |

## Rule
| Size | Critical | High | Medium | Low | Not supported |
|---|---|---|---|---|---|
| Tiny | 2 | 3 | 4 | - | 5 to 8 |
| Small | 4 | 2, 3 | - | 5 | 6 to 8 |
| Medium | 6, 7, 8 | 2 to 5 | - | - | - |
| Large | 8 | 2 to 7 | - | - | - |
| Huge | 8 | 2 to 7 | - | - | - |
| Gigantic | 8 | 2 to 7 | - | - | - |

2 players are tested on every size.

| Priority | Meaning | Test matches | What it must meet |
|---|---|---|---|
| Critical | The number the size was designed for | 3 | Everything, or the version is not published |
| High | Can happen in a normal game | 2 | Continents as spec 010 says, bases with room and a way out, no empty island, or the version is not published |
| Medium | A little over the capacity | 1 | It loads and can be played; weak points are listed as known problems |
| Low | Not recommended | 0 | Not tested; the README says so |
| Not supported | Does not fit by design | 0 | Not tested; the README says so |

The map does not block any combination: the game still lets the player choose it.

## Acceptance criteria
- [x] The test plan of each version has exactly the matches of this table.
- [x] The report shows the priority and the result of every combination.
- [x] The README says which numbers of players are recommended for each size.

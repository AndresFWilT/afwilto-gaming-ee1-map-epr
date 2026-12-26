# 003 - Islands worth fighting for
Status: Implemented | Type: feature | Target: v2.0.0

## Problem
Islands often have no resources, so there is no reason to explore them.

## Requirements
1. There are few islands, so that the players fight for them (owner, 2026-12-26):

   | Players | Islands | Islands with resources |
   |---|---|---|
   | 2 | 1 | 1 |
   | 3 | 1-2 | at least 1 |
   | 4 | 2 | 2 |
   | 5 | 2-3 | at least 2 |
   | 6 | 3 | 3 |
   | 7 | 3-4 | at least 3 |
   | 8 | 4-5 | at least 4 |

   The table applies to every map size. An island may end up joined to a continent by a strip of land; the owner is
   fine with that, and it still counts as one of the islands.
   From v2.1.0 the island is optional on Tiny and Small maps: there it can become part of the continent (owner,
   2026-12-26).
2. Not every island needs resources, but there are never fewer with resources than the table says.
3. They work as strategic points: exploring them and holding a base there should feel indispensable.

## Decision
- The mix changes per island. An island worth the trip has several resource types.

- Islands do not have to be richer than the continent (owner, 2026-12-26; this replaces the earlier rule that
  they had to be). What matters is that they have resources too, so that it is worth going there.

## Research result (2026-12-26)
Possible, and tried in the game. The game has two kinds of neutral land. "Outer" neutral lands join the continent;
"inner" ones are kept apart from each other and from the players, so they become islands. The map uses only that
kind for the islands. The pieces that join the continents (spec 010) are neutral land too and get the same amount.

What decides how rich an island gets:
- The amount is per island, not a total. The game fills an island type by type, gold first, so asking for a lot of
  gold leaves no room for iron.
- Resources only fit on the part that is not flat and not too high. A fully flat island stays empty, and so does a
  very mountainous one. About half flat works best.

## Acceptance criteria
- [ ] No match has more islands than the table. A player's own island does not count.
- [ ] Every match on Medium or bigger maps has the islands with resources that the table asks for.

## Result in v2.0.0
Counted by the tool in 75 matches: islands joined to the continent are the reason why most matches differ from the
table. 73 of 75 have the islands with resources when the joined ones count too. The two others are in the report.

## Result in v2.1.0
The water around the edge of the map (spec 005) pushes the islands inwards. On Tiny and Small 7 of 13 test matches have
no island that can be told apart; on the bigger sizes 3 of 62. The owner saw the pictures and accepted it.

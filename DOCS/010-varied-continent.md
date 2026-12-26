# 010 - Continents that are different every time
Status: Implemented | Type: feature | Target: v2.0.0

## Problem
Seen by the owner while playing the v2.0.0 candidate:
1. Each player starts in one single biome, the same on all of the player's land.
2. Mountain ranges tend to go towards the centre, like a border between the players' lands.
3. The main continent always has the same shape.
4. There is always one single continent. The owner never asked for that: it was added by the implementer in spec 001.

## Requirements
1. There is some randomness of biomes, also inside the land of each player.
2. Mountains and ranges are placed with randomness, not only as borders between players.
3. The shape of the main continent changes from match to match.
4. A match can have one continent, two or more.

What stays from spec 001: no ring of mini continents, one around each player, with a lake in the centre.
This spec replaces requirement 1 of spec 001 (one single continent).

## Decision
| Size | Continents |
|---|---|
| Tiny, Small | One; two would look like mini continents |
| Medium | Almost always one, sometimes two |
| Large, Huge, Gigantic | One, two or more, above all with many players |

When there are several, the players are spread among them. With 2 players, each one can have a continent.

A player can also start alone on an island, only if that island has the resources (owner, 2026-12-26).

## Cause
1. The setting that matches trees and ground (spec 002) gives one climate to each piece of land, and each player
   has exactly one piece.
2. Mountains only grow on the part of a land that is not flat. The flat part is around the base, so what is left
   for mountains is the edge, where two lands meet.
3. The coast was made more regular to keep the islands apart (spec 003), and every size uses fixed values.

## Approach to try
- Add extra pieces of land inside the continent, in random number and place. Each brings its own climate with its
  own trees, so spec 002 still holds, and they also change the shape of the coast.
- Split the flat ground of each player into several parts, so mountains can also grow inside a land.
- Use random values within a range, instead of fixed ones, for the size, the coast and the distance to the centre.


## Risk
- Players on different continents need ships or planes to meet, so the game lasts longer.
  Checked on 2026-12-26: the computer does cross the sea. In 2 of 2 matches (Tiny, 2 players, one continent each,
  Hard, Middle Ages) its cavalry landed and killed citizens about 4 minutes after the start.
- The extra pieces also bring ore to the continent. That is fine, as long as the islands keep theirs (spec 003).
- A more irregular coast can touch the islands, and more mountains can take room from the bases.

## Acceptance criteria
- [ ] Most players have more than one biome on their land, and every tree still matches its ground.
- [ ] Across the test matches there are ranges at borders, inside a player's land and near the coast.
- [x] Matches with the same size and players show clearly different shapes.
- [x] Across the test matches there are some with one continent and some with two or more.
- [ ] No match is a ring of mini continents around a lake.
- [ ] Every player who starts alone on an island has gold, iron, stone, food and wood on it.
- [ ] Specs 003 and 004 still hold: a few separate islands to fight for, bases with room and a way out.

## Result in v2.0.0
The report of v2.0.0 has 75 matches. In 17 the lands form a ring or go around a lake, 13 of them with 2 or 3 players,
and in 27 there are few mountains inland. The owner approved the version on 2026-12-26 after playing it, before these numbers were
counted. Players alone on an island had gold, iron, stone and trees in every match; food was not counted.

## Change for v2.1.0: lakes instead of the ring with 2 or 3 players
Status: Implemented (approved by the owner, 2026-12-26) | Target: v2.1.0

Seen in 60 test matches of the v2.1.0 candidate: 7 rings, all in matches without rivers and with 2 or 3 players
(7 of 22). None with rivers, none with 4 players or more. All 7 are combinations of High priority (spec 009).

- Cause: with few players there is little land, split into many pieces that start far from the centre.
- Change: in matches without rivers and with 2 or 3 players, more land in fewer pieces, closer together, as in the
  matches with rivers.
- Lakes: these matches can have lakes inside the continent. A lake is water closed in by one big land; it is not a
  ring, where small round lands stand around open sea (owner, 2026-12-26).
- The ring stays as a rarity: 5 % of these matches (owner, 2026-12-26).
- With several continents there are three big lands at most: four stand in a circle and look like the ring.
- On Large, Huge and Gigantic half of these matches have several continents, on Medium one in ten (15 % before), on Tiny
  and Small none.
- What stays: the table of the decision above (one continent, two or more on the bigger sizes), the matches with
  rivers, and all matches with 4 players or more.
- The net shape that some matches with rivers have: see "Open sea" in spec 005.

Accepted by the owner on 2026-12-26:
- Half of the matches with one continent use the recipe that leaves water in the middle. It does not always close: some
  end as a bay, or with no water.

Acceptance criteria:
- [x] In matches with 2 or 3 players without rivers, on every size, a ring comes only from the 5 % that asks for it.
- [x] Some of these matches have a lake inside the continent, and it does not take the room of a base.
- [ ] Large, Huge and Gigantic still have matches with one continent and matches with two or more.
- [x] The matches without rivers and with 4 players or more only change in the water around the edge of the map.
- [ ] Every player still has room for the base, and the island to fight for still has resources.

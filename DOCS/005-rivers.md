# 005 - Rivers
Status: Implemented | Type: feature | Target: v2.1.0

## Requirement
1. The continent can have rivers.
2. Sometimes a river splits the continent, like the Amazon.

## Decision
- Both. Most rivers can be crossed by land units; a few, very rarely, cut the way completely.

## Research result (2026-12-26)
- The game cuts a river along every border between two lands. There is no way to choose which borders.
- The setting for crossings works, although no stock map uses it. Raised just above the water, a crossing is dry
  land with the climate of the land around it.
- A river needs lands that touch, so the players start closer together than in a match without rivers.
- One recipe does not fit all (owner's idea: a recipe per map size). With up to 4 players the lands are close
  together. With 5 or more they are less in a circle and the crossings are wider; otherwise the continent looks
  like a flower.
- The crossings also join the islands to the continent. Spec 003 accepts that.
- Filling land (`LandfillPercentage`) breaks the shape of the map and is not used.

## Chances
Accepted by the owner on 2026-12-26:
- Half of the matches have rivers; the other half have none.
- One in ten of the matches with rivers has no crossings: the rivers cut the way completely.

## Open sea (owner, 2026-12-26)
Seen by the owner while playing the second candidate: long strips of land join everything like a net, so a navy is
useless because ships cannot sail around the world.

- Measured in 75 matches: in 21 ships could not reach at least a tenth of the water; in the worst ones they reached a quarter.
- Cause: the game joins every land with crossings, also the islands on the edge of the map, and each strip cuts the sea.
- Requirement: ships can sail around the world. The net stays only as a rarity, like the ring: 5 % of the matches with
  rivers, 2.5 % of all.
- Change: water all around the edge of the map, in every match. Matches with rivers have less land, more compact, with
  the islands a little away from the edge. The long arms were lands without room, which grew along narrow gaps.
- Result in 31 matches with the real chances: ships reach 90 to 100 % of the water, and one match looks like a net.
- Result in the 75 matches of the report: ships reach 92 to 100 % of the water in 74, and 51 % in one (Medium, 7
  players). 6 matches have long strips of land, more than the 2.5 % asked for; ships can sail around the land in all six.
- A reviewer who saw only the pictures calls the rivers arms of the sea. The README describes them that way.
- The owner saw the report and approved the version with the cut sea in that match and with the strips.

## Acceptance criteria
- [x] Except in the rare net, ships can reach at least 90 % of the water, on every size.
- [ ] With rivers, the land still looks like one continent, on every map size.
- [ ] Land units can walk from one side to the other over the crossings.
- [ ] Ships can sail on the rivers. A crossing is land, so it stops them.
- [ ] In a match without crossings (never with more than 4 players on Tiny, Small and Medium, where a small land missed stone), every player has all the resources on their own land.
- [ ] Matches without rivers are the same as before, except with 2 or 3 players (change for v2.1.0 in spec 010).

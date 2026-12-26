# 005 - Rivers
Status: Approved | Type: feature | Target: v2.1.0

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

## Proposals
Not accepted yet by the owner:
- Half of the matches have rivers; the other half stay as they are now.
- One in ten of the matches with rivers has no crossings: the rivers cut the way completely.

## Acceptance criteria
- [ ] With rivers, the land still looks like one continent, on every map size.
- [ ] Land units can walk from one side to the other over the crossings.
- [ ] Ships can sail on the rivers. A crossing is land, so it stops them.
- [ ] In a match without crossings (never with more than 4 players on Tiny, Small and Medium, where a small land missed stone), every player has all the resources on their own land.
- [ ] Matches without rivers are the same as before.

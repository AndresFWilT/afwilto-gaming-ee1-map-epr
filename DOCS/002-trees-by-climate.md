# 002 - Trees, resources and animals that match their climate
Status: Implemented | Type: feature | Target: v2.0.0

## Problem
1. Where grassland continues into snow, the forest patch that reaches the snow keeps the grassland trees.
2. The same happens with some resources: they sit on a patch of ground that does not belong to that climate,
   for example brown soil in the middle of the snow. The owner saw both again in the v1.1.0 pictures.
3. Animals do not fit where they live. A hippopotamus was seen on snow.

## Requirements
1. Trees on snow are winter trees; trees on grassland are grassland trees.
2. A forest that crosses a climate border does not carry one climate's trees into the other.
3. The ground around a resource is the ground of the climate it is in.
4. Animals fit the environment they are in, following the way the game itself does it.

## Proposals
- Dry areas use palm trees, following the same rule.

## Research result (2026-12-26)
Possible, and tried in the game. The setting `MapCharacteristics (PlanetsMap)`, made for the space maps, gives
each land its own climate and picks the trees tile by tile. It also works on a continent with sea. Leaving out
`ResourceTerrainTexture` removes the patches under the resources.

Good side effect: the climates are shared out between the lands, so they are more even than in v1.1.0.
To watch: borders between climates are sharper, and neighbouring players can have different climates.

Animals: the game cannot choose an animal by climate tile by tile, as it does with trees. It uses one list of
animals per map type. The snow, grassland and desert lists of the game share only two animals, goat and horse, so
the map uses those two and they fit everywhere. The list is in one file of its own (`Animals.rmv`) so it is easy to
change or reuse. The hippopotamus came from the game's Continental script, which places two next to every Capitol
unless the whole map is a winter map; the map no longer uses that script.

![Trial](research/002-climate-trial.webp)

## Acceptance criteria
- [x] In 3 generated maps, seen from above by a fixed camera route, no tree stands on another climate's ground.
- [x] In the same maps, no resource has a patch of another climate's ground around it.
- [x] In the same maps, every animal on land is one that the game uses in that climate.
- [x] Snow, grassland and dry land appear in every test match.

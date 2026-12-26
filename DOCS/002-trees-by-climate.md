# 002 - Trees and resources that match their climate
Status: Draft | Type: feature | Target: v2.0.0

## Problem
1. Where grassland continues into snow, the forest patch that reaches the snow keeps the grassland trees.
2. The same happens with some resources: they sit on a patch of ground that does not belong to that climate,
   for example brown soil in the middle of the snow. The owner saw both again in the v1.1.0 pictures.

## Requirements
1. Trees on snow are winter trees; trees on grassland are grassland trees.
2. A forest that crosses a climate border does not carry one climate's trees into the other.
3. The ground around a resource is the ground of the climate it is in.

## Proposals
- Dry areas use palm trees, following the same rule.
- Not solved yet: animals do not follow the climate. A hippopotamus was seen on snow. It would need its own research.

## Research result (2026-12-26)
Possible, and tried in the game. The setting `MapCharacteristics (PlanetsMap)`, made for the space maps, gives
each land its own climate and picks the trees tile by tile. It also works on a continent with sea. Leaving out
`ResourceTerrainTexture` removes the patches under the resources.

Good side effect: the climates are shared out between the lands, so they are more even than in v1.1.0.
To watch: borders between climates are sharper, and neighbouring players can have different climates.

![Trial](research/002-climate-trial.webp)

## Acceptance criteria
- [ ] In 3 generated maps, seen from above by a fixed camera route, no tree stands on another climate's ground.
- [ ] In the same maps, no resource has a patch of another climate's ground around it.
- [ ] Snow, grassland and dry land appear in every test match.

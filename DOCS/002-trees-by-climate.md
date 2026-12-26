# 002 - Trees that match their climate
Status: Draft | Type: feature | Target: v2.0.0

## Problem
Where grassland continues into snow, the forest patch that reaches the snow keeps the grassland trees.
The resource does not look coherent with the ground.

## Requirements
1. Trees on snow are winter trees; trees on grassland are grassland trees.
2. A forest that crosses a climate border does not carry one climate's trees into the other.

## Proposals
- Dry areas use palm trees, following the same rule.

## Risk
The game's forests are defined for the whole map. It is not yet known whether a forest can be tied to a
climate. This must be investigated first; if it is not possible, the owner decides on an alternative.

## Acceptance criteria
- [ ] In 3 generated maps, no grassland trees stand on snow and no winter trees on grassland.

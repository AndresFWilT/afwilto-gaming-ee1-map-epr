# 003 - Islands worth fighting for
Status: Draft | Type: feature | Target: v2.0.0

## Problem
Islands often have no resources, so there is no reason to explore them.

## Requirements
1. Every island has resources.
2. Islands are richer than the continent itself.
3. They work as strategic points: exploring them and holding a base there should feel indispensable.

## Decision
- The mix changes per island, but each island has several resource types, enough to make the trip worthwhile.

## Approach to try
Make every neutral land an island, apart from the coast. The game sets resources for neutral lands separately from
players, so raising that amount would make only the islands richer.

## Risk
The game sets resources for "neutral land" in general. It is not yet known whether islands can be given
more than neutral land inside the continent.

## Acceptance criteria
- [ ] In 3 generated maps, no island is empty and each has several resource types.
- [ ] Islands hold more resources for their size than the continent.

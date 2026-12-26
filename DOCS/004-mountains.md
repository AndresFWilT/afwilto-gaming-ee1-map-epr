# 004 - Mountains
Status: Implemented | Type: feature | Target: v2.0.0

## Problem
There are almost no mountains. The map is very flat.

## Requirements
1. The map has mountains.
2. They change the strategy, for example by forcing routes or giving positions to defend.

## Decision
- A mix of everything: large ranges, plus separate mountains both small and large.

## Acceptance criteria
- [x] Mountains are visible in every generated map.
- [x] Every player still has flat ground to build a base and a land route out of it.

## Result in v2.0.0
All 75 matches have mountains. In 27 of them they are mostly on the coasts (see spec 010).

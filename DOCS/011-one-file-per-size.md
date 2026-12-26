# 011 - One file per map size
Status: Implemented | Type: structure | Target: v2.0.0

## Problem
The values of all six map sizes are mixed inside `Land` and `Resources`, and Large, Huge and Gigantic share the
same ones. Changing one size can change another by mistake.

## Requirements
1. Each map size has its own file with its own values.
2. What is common to every size stays in the common files.

## Decision
The main file finds the size of the match and loads the file of that size, the same way the game's own maps do.

| File | Holds |
|---|---|
| `Earth planet randomizer.rmv` | Chooses the file of the size |
| `Sizes/Tiny`, `Small`, `Medium`, `Large`, `Huge`, `Gigantic` | Amount of land, height of the mountains, chance of several continents, islands, resources |
| `Animals`, `Climate`, `Land`, `Resources` | What is the same for every size |

## Acceptance criteria
- [x] Every size loads its own file and starts a match.
- [x] `Land` and `Resources` have no values that depend on the map size.

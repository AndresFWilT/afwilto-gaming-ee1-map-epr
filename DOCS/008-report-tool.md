# 008 - Report tool
Status: Implemented | Applies to every version from v1.1.0

## Owner's definition
1. The report, the screenshots and the rest of the process are deterministic: a tool makes them, not an AI
   model by hand.
2. The texts and the analysis are written by an AI model, and that model is Sonnet, not Opus.

## Who does what
| Step | Done by | Output in `DOCS/releases/data/<version>/` |
|---|---|---|
| Which matches to play and what to check | Defined in advance | `plan.json` |
| Play, take the pictures, name them | Tool: `tools/report.py capture` | `captures.json` and the pictures |
| Look at every picture, judge it, write the texts | Sonnet | `analysis.json` |
| Count the results and build the pages | Tool: `tools/report.py build` | the HTML report and the screenshots page |
| Prove that nothing was changed by hand | Tool: `tools/report.py check` | pass or fail |

## Rules
- The same input files always give exactly the same report, byte by byte.
- The tool publishes every match in the plan. A start that fails is repeated and counted in the report.
- The pictures of the game are always the first match of each group. Nobody picks them.
- Sonnet gives a verdict per match. The totals are counted by the tool.
- The tool stops if a match has no verdict, if a picture changed, or if the map files are not the ones tested.

## Limit
The game creates a random map every time, so capturing again gives other maps. What is deterministic is the
process and the report made from those captures.

## Acceptance criteria
- [x] Building twice gives identical files.
- [x] `check` fails if a picture, a map file or the report is edited by hand.
- [x] Every result in the report comes from `analysis.json`, written by Sonnet.

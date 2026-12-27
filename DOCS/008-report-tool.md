# 008 - Report tool
Status: Implemented | Applies to every version from v1.1.0

Since 2026-12-26 the camera flights of `capture` are done by a tool outside this repository (spec 012).

## Owner's definition
1. The report, the screenshots and the rest of the process are deterministic: a tool makes them, not an AI
   model by hand.
2. The texts and the analysis are written by an AI model, and that model is Sonnet, not Opus.
3. A second Sonnet without any context reads the report and corrects the descriptions to what it sees, to find out
   whether the map is what it was meant to be (2026-12-26).

## Who does what
| Step | Done by | Output in `DOCS/releases/data/<version>/` |
|---|---|---|
| Which matches to play and what to check | Defined in advance | `plan.json` |
| Play, take the pictures, name them | Tool: `epr capture` | `captures.json` and the pictures |
| Fly the camera over some matches, always the same route (from v2.0.0) | Tool, with the route in `plan.json` | the flight pictures |
| Count the ore on each island and on the continent (from v2.0.0) | Tool, on the minimap picture | `captures.json` |
| Look at every picture, judge it, write the texts | Sonnet | `analysis.json` |
| Read the finished report without knowing the specs or the history, and correct its texts (from v2.0.0) | Another Sonnet, which gets only the report and its pictures. It cannot change verdicts or counts | `analysis.json` |
| Count the results and build the pages | Tool: `epr build` | the HTML report and the screenshots page |
| Build the small report of phase 1 (from v2.0.0) | Tool: `epr preview`, with texts by Sonnet | nothing: it is not published |
| Prove that nothing was changed by hand | Tool: `epr check` | pass or fail |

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

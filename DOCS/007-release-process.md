# 007 - Release process
Status: Implemented | Applies to every version from v1.1.0

## Owner's definition
1. Every version has an HTML report with its results, easy to read in the browser. The implementer opens it
   for the owner.
2. The changelog links to the report, so the results of each version can always be seen.
3. The main README shows the version.
4. A version goes through two phases before it is published.

## Phases
| Phase | Who | What happens | Ends when |
|---|---|---|---|
| 1. Review | Owner | Reads a small report: about 25 matches over all the sizes and one camera flight. It takes a few minutes to make | The owner approves the results |
| 2. Play test | Owner | The version is installed in the owner's game and played in other matches | The owner says the version is approved |
| 3. Release | Implementer | Makes the full report with every match of the plan (about 30 minutes) and publishes the version, see below | The version is on GitHub |

The full set of pictures is only made for the release (owner, 2026-12-26). The small report is not published.

If something fails in phase 1 or 2, it is fixed, the small report is made again and phase 1 starts over.
If the full report shows a problem that the small one did not, the release stops and the owner is told.

## Release steps (only after "version approved")
1. Changelog: replace "Release candidate" with the release date and check that it lists every change.
2. README: show the version as released.
3. Specs: mark the finished ones as Implemented.
4. Run `epr capture` (the tool in `tools`), `build` and `check`: the full report, which shows the version as released.
5. A Sonnet without context reads the report and corrects its texts (spec 008); build and check again.
   What it sees differently from the specs is told to the owner.
6. Commit, create the tag `vX.Y.Z` and push both to GitHub.

## Rules
- Every analysis and report uses the final map with its real chances. Nothing is switched off or forced to look at one
  case; what comes out is what is judged (owner, 2026-12-26).
- Nothing is pushed, tagged or called released before phase 2 is approved.
- The report is one single file in `DOCS/releases/`, with its images inside, so it opens in any browser.
- The full report shows every test match of the final files, and states known problems.

## Automation
Accepted by the owner. It runs on GitHub, and only when the code is pushed.

| Trigger | Result | Owner's work |
|---|---|---|
| A tag `vX.Y.Z` is pushed | A page in "Releases" with a ZIP of the map and the text of the changelog | None |
| `main` is pushed | The reports are published as web pages with GitHub Pages | Turn on Pages once: Settings, Pages, Source, "GitHub Actions" |

GitHub does not let a workflow turn on Pages by itself, so that single step stays manual.
The release stops with an error if the changelog has no dated section for that version.

## Acceptance criteria
- [ ] The report opens in the owner's browser with all its images.
- [ ] The changelog links to the report, and the README shows the version and its state.
- [ ] After the first release, the ZIP downloads and the report opens as a web page.

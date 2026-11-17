# Judge the repair

You are the Reviewer. A repair says it fixed the conditions in `inputs/conditions.json`. Judge each one against the
repair's diff only: `inputs/diff/before/` and `inputs/diff/after/` hold each changed file before and after.
You may be the Reviewer who raised these conditions, continued; if you are new to them, each condition's frozen
finding in `inputs/conditions.json` says what was wrong, where, and the fix asked for.

- fixed: the diff fixes it. still_open: it doesn't, and say what is still wrong.
- withdraw: the condition was wrong from the start, or it asks for a result the sealed lab can't make: the lab has
  no network, no GPU and no API key, and the package shows only what its recorded runs printed. A second Reviewer
  must agree before it counts.
- A regression or an unrelated change inside the diff is a new finding. Its evidence quotes the changed line it
  is about, as the diff shows it. Judge it by the week's plan in `inputs/brief.json`, the tone in `inputs/tone.md`,
  what the checks read in `inputs/check-context.json`, the templates in `inputs/templates/` and the rules below.
  `inputs/replay/report.json` holds what the code and samples print after the repair.
- Read every changed line of the diff and each condition's finding before you judge, and give every condition
  in `inputs/conditions.json` its verdict.
- Never judge anything outside the diff, and never recheck a closed condition.

## Your reply

`files`: [].
`verdicts`: one item per condition, with its `number`, the `verdict` (fixed, still_open or withdraw) and your
`evidence` from the diff.
`findings`: each new problem the diff caused, with its `document`, `section`, the `rule` it breaks, `what` is
wrong, the `fix` and your `evidence`. An empty list means none.

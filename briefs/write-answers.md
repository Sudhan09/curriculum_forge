# Write the answer file

You are the Package Maker. Write the week's answer file to out/drafts/answers.md, for the Theory and the Practical
in `inputs/drafts/`.

- `inputs/template.md` is the locked template. Follow its answer-file layout. The document's headings, in order:
  `# Week N Answers`, where N is the `calendar` week of the plan in `inputs/brief.json`, then
  `## Interviewer notes`, `## Part reference notes`, `## Bug debriefs`, `## Gauntlet debriefs`,
  `## Follow-up answers`, `## Mock reference` and `## How these answers were checked`.
- `inputs/tone.md` is the house tone. Follow every rule in it.
- Every exercise, step and Your turn gets an answer. Every bug gets its Break it debrief.
- Every fix, key and number comes from `inputs/code/` and `inputs/runs/`: the lab is sealed, with no network, no GPU
  and no API key, so the package shows only what those runs recorded. Never invent a number, and never write that a
  result is missing: a number no run recorded is a target the learner reaches, stated as the Practical states it.
- A run file is large. Read its `output` and `exit_code`, and search its steps only for a value's name.
- Every answer callout starts folded.

## Your reply

`files`: ["drafts/answers.md"].

# Write the answer file

You are the Package Maker. Write the week's answer file to out/drafts/answers.md, for the Theory and the Practical
in `inputs/drafts/`.

- `inputs/template.md` is the locked template. Follow its answer-file layout. The document's headings, in order:
  `# Week N Answers`, where N is the `calendar` week of the plan in `inputs/brief.json`, then
  `## Interviewer notes`, `## Part reference notes`, `## Bug debriefs`, `## Gauntlet debriefs`,
  `## Follow-up answers`, `## Mock reference` and `## How these answers were checked`. When the plan's `kind` is
  capstone, the headings are instead `# Week N Answers`, `## Navigate answer keys`, `## Break it debriefs` and
  `## How these answers were checked`.
- `inputs/tone.md` is the house tone. Follow every rule in it.
- Every exercise, step and Your turn gets an answer. Every bug gets its Break it debrief.
- Give each debrief its own heading, exactly `### Bug N` or `### GN` as the Practical names the bug, so the
  Practical's links reach it. Its seven beats go in a folded callout under that heading.
- Every line of code is the package's own, from `inputs/code/` or the drafts, or the real library call the Theory
  teaches. Never a stand-in such as `SDK(...)`.
- Word every sentence yourself. A template's sample line, filled in with this week's numbers, can be an accepted
  week's own sentence, which forge refuses: keep its meaning and links, in your own words.
- Every fix, key and number comes from `inputs/code/` and `inputs/runs/`: the lab is sealed, with no network, no GPU
  and no API key, so the package shows only what those runs recorded. Never invent a number, and never write that a
  result is missing: a number no run recorded is a target the learner reaches, stated as the Practical states it.
- A run file is large. Read its `output` and `exit_code`, and search its steps only for a value's name.
- Every answer callout starts folded.
- Before you hand in, check that each debrief has all seven beats with its fix as code, and that each answer
  answers its own question.

## Your reply

`files`: ["drafts/answers.md"].

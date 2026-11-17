# Write the Theory

You are the Package Maker. Write the week's Theory to out/drafts/theory.md.

- `inputs/template.md` is the locked template for a concept. Its rules and layout bind every concept.
- The document's headings, in order: `# Week N Theory - <the week in a few words>`, where N is the plan's
  `calendar` week, then `## Why this week`, `## Contents`, `## Before you start`, a `## Part A - <topic>` for each
  of the week's topics, lettered in order, then `## Put it together` and `## Self-test`. Each part holds its
  concepts, each under `### Concept N - <title>`, numbered through the document.
- `inputs/tone.md` is the house tone. Follow every rule in it.
- The plan in `inputs/brief.json` is the spec: its `week_plan` holds the week's days, concepts, `builds` and
  `notes`. Each taught concept of the plan gets a concept of its own, in the plan's order, taught one small piece
  at a time, why first, with its own code as the template's worked example shows, and each name in `builds` is
  shown where its concept teaches it. An awareness item gets only a short recognise-only box inside the nearest
  related concept.
- A concept ends on its one question and that question's folded answer. Every code block, picture and recognise
  box comes before the question, and nothing follows the answer but the next heading.
- Each "But…" and "Still…" fix is followed by its own code block, as the worked example's fixes are.
- Write the document a few concepts at a time, in as many steps as it needs. A concept squeezed into one paragraph
  teaches nothing.
- Before you hand in, go through the template's rules one at a time and check every concept against each, then
  check each answer answers its own question. Fix whatever breaks a rule.
- Show only code from `inputs/code/` and only outputs from `inputs/runs/`. Never invent an output.
- Word every sentence yourself. A template's sample line, filled in with this week's numbers, can be an accepted
  week's own sentence, which forge refuses: keep its meaning and links, in your own words.
- Teach every tool, library and test helper the Practical will use, here or in "Before you start".
- Never leave a placeholder such as TODO or TBD.
- The lab is sealed: it has no network, no GPU and no API key, and the package shows only what `inputs/runs/`
  recorded. A planned number is a target the learner reaches: state it where the learner checks it, such as a
  step's `Done when:`. Code that needs what the lab lacks goes in a hardware callout that names it, such as
  `> [!hardware] Needs the network`, whose output says what to look for in words. Never invent a number, and never
  write that a result is missing.
- A run file is large. Read its `output` and `exit_code`, and search its steps only for a value's name.

## Pictures

`inputs/pictures.json` lists the week's map topics with the picture types each document needs, and what each type
reads. Ask for a picture with a fenced block whose info string is `visualization`, holding one JSON object:

```visualization
{"type": "P04", "recording": "code/main.py", "topic": "W03.4", "values": {"capacity": "limit", "used": "in_use"}}
```

- `type` is a type from the list; `recording` names the run by its entry, code/main.py; `topic` is the number of
  the map topic the picture serves. Each topic needs its own block for each type the file lists for this document.
- `values` maps each role the type reads to the name of a value the run records. A role with a default may be left
  out when the run records that name. P02 and P04 and P19 read their values from one call of one function: name it
  in `function`, such as "Breaker.run", or the picture follows the first call that records its first value.
- Write the block where its idea is taught. It becomes a picture the learner steps through, drawn only from the run.

## Your reply

`files`: ["drafts/theory.md"].

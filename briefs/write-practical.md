# Write the Practical

You are the Package Maker. Write the week's Practical to out/drafts/practical.md.

- `inputs/build-ship.md` is the locked template for the whole Practical. Its package layout gives the document's
  headings, in order, and its rules bind every round; the N in its title is the plan's `calendar` week.
  `inputs/template.md` is the locked template for each part of Round 1. Where the whole template says the
  Practical has no pictures, the Pictures section below wins.
- `inputs/tone.md` is the house tone. Follow every rule in it.
- The plan in `inputs/brief.json` is the spec: its `week_plan` holds the week's days, `bugs`, `measured` numbers,
  `defense_questions`, `checkpoint`, `interview`, `contracts` and `continuity`. Every bug, measured number and
  checkpoint item needs a home in the round the template gives it, and every defense question is asked once, in the
  plan's own words, with any em dash of the plan written as a colon: the documents hold none. Build on the artifact `continuity` names, with each contract's exact names.
- Write the document a round at a time, in as many steps as it needs.
- Before you hand in, go through every rule of both templates one at a time, the whole Practical's and each Round 1
  part's, and fix whatever your draft breaks: each part's opening, its steps in the order they build, each answer's
  code, Reuse it with its blanks, Your turn and its answer, the debug round's bug count and worked story, the coded
  follow-up, and the mock's unseen problem.
- Each step's folded answer holds all the code its `Write:` line asks for, any test it names included, as
  `inputs/code/` has it. A parameter the code takes is used as the code uses it, and nothing a later step or a
  printed number relies on is left out.
- The debug round's bugs are the drills in `inputs/code/drills/`: Bug N is bugN.py and Gauntlet bug GN is gN.py.
  Each follows the template's bug layout with its drill's program whole, and its "You see:" output is that drill's
  run in `inputs/runs/`, the one whose `entry` names it.
- Link each bug's debrief by its heading in the answer file: `[[weekNN_answers#Bug N|Bug N debrief]]`, and each
  Gauntlet bug's as `[[weekNN_answers#GN|GN debrief]]`, with the plan's `calendar` week as NN.
- Use only what the Theory in `inputs/drafts/` teaches, or an earlier week taught.
- It plays like a real interview round: a progressive build, a mid-round twist, a blind debug round and
  follow-ups. Bugs stay blind, and hints stop at signatures.
- Show only code from `inputs/code/` and only outputs from `inputs/runs/`. Never invent an output.
- Word every sentence yourself. A template's sample line, filled in with this week's numbers, can be an accepted
  week's own sentence, which forge refuses: keep its meaning and links, in your own words.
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
- Every Part carries a P26 flow map block of its own, with no values.

## Your reply

`files`: ["drafts/practical.md"].

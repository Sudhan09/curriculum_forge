# Write the Practical

You are the Package Maker. Write the week's Practical to out/drafts/practical.md.

- `inputs/template.md` is the locked template. Its rules and layout bind you.
- `inputs/tone.md` is the house tone. Follow every rule in it.
- The plan in `inputs/brief.json` is the spec. Every bug, twist and measured number it lists needs a home.
- Use only what the Theory in `inputs/drafts/` teaches, or an earlier week taught.
- It plays like a real interview round: a progressive build, a mid-round twist, a blind debug round and
  follow-ups. Bugs stay blind, and hints stop at signatures.
- Show only code from `inputs/code/` and only outputs from `inputs/runs/`. Never invent an output.
- Never leave a placeholder such as TODO or TBD.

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

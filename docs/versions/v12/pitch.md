# Pitch for curriculum_forge, round 1

Owner: Hari
Date: 2026-11-16
Discovery brief: [docs/brief.md](brief.md) (brief-1). The agreed grounds are in agreed.txt.

## Problem

When a learner asks for their next week of study, no engine delivers it clean on a $20 plan: study_master's weeks
arrive with issues, and the repo engine's clean week costs about four hours and half of a top plan's usage window.
Example: the repo engine's week 27 took 3 h 48 min, then the owner hit the plan's limit and waited 3 more hours.

## Size limit

30 build sessions (owner, 2026-11-16). A session is one sitting of the build loop, a few hours long. Must-haves
are about 18 sessions, exactly the 18 that are 60% of the limit. (The owner first picked 20; the estimate of the
chosen must-haves raised it to 29, and container support for the labs raised it to 30.)

## Solution

A few fresh agents with small, focused briefs, driven by the engine as fixed code.

```text
Claude Code or Codex ──(the forge skill)──► MCP server ──► internal API ──► orchestration engine
                                                                               │
        Research Warehouse   Design Warehouse   Package Warehouse   (plain folders in each course)
                                                                               │
  generate package W03:  Package Maker ──► engine runs code + every check ──► Coach ──► Reviewer
                              ▲                                                           │
                              └──────── fixes, with the whole package in view ◄── issues ─┘
                                        (Reviewer re-checks only what changed)
                         clean ──► delivered with its reading page ──► next package
```

- **The engine** runs the loop step by step as fixed code, so the order never drifts. It starts each agent as a
  fresh session on the learner's own AI plan, gives it only what its step needs, and saves its finished work in a
  warehouse, so a plan limit only pauses the loop.
- **The internal API and the MCP server** share one core. In round 1, MCP is the front door from Claude Code and
  Codex.
- **Package Maker** writes the Theory, Practical and Answers and the week's real code, from the repo's compiled
  plan for that week, the approved templates, the tone rules and the previous week's real work.
- **The engine** runs every code sample, replays every shown output, records the runs that feed visualizations,
  and runs every check: lines, words, tone, template, connection, taught before used, plan coverage, and no
  accepted text in the inputs.
- **Coach** tailors the week to the learner's profile: their computer, hours, study days and settings.
- **Reviewer** reads the week in a fresh read-only session and names each issue with its exact place and fix.
  Package Maker fixes with the whole package in view; a stuck section is rewritten from scratch.
- **The reading page** shows the three documents and steps through each visualization's recorded run, in the
  leetcode-claude colours, until Fable's website replaces it.
- **Course data, not engine code:** the week plans, templates, tone rules, visualization map (pictures.md) and the
  lab setup (Python 3.14, Postgres, small local models) all belong to the AI Engineering course. The engine never
  names a course.
- **Labs run in containers** (Docker, or Podman, which runs the same images): lesson code and lab services run in
  the containers the course data names, the same on Windows, Mac and Linux. The engine itself stays a normal
  program, because it needs the learner's Claude Code or Codex login.

## Must-haves

| Part | Sessions |
| --- | --- |
| Engine core: the loop, internal API, warehouses, pause and resume | 2 |
| MCP front door and the forge skill | 1 |
| Agent runner on Codex and Claude Code, reading usage | 1.5 |
| Course data: week plans, templates, tone rules, visualization map, labs | 1 |
| Package Maker: writing and building | 1.5 |
| Code runner in containers, output replay, run recorder | 2 |
| Checks, passing all 30 accepted weeks with no false alarms | 2 |
| Reviewer and fix loop | 1 |
| Coach: tailoring to the learner's profile | 0.5 |
| The 15 visualization types the proof weeks need (14 from pictures.md plus the flow map) | 3 |
| Reading page | 0.5 |
| "Run my code": the learner's own Practical run, recorded and replayed on the reading page | 0.5 |
| Proof runs and fixing the owner's findings | 1.5 |
| **Total** | **18** |

## Nice-to-haves

- ~ A usage report per step, showing where each week's usage went.
- ~ Remaking one section on request.
- ~ A third AI tool, such as OpenCode.

## Risky parts

| Risky part | Decision, cut, or quick test | Result |
| --- | --- | --- |
| Where the proof weeks' plans come from | Decision: the repo's compiled plans for all 57 weeks, read as course data | Decided |
| 15 visualization types fed by recorded runs | Decision: build all 15; stop rule at 6 sessions | Decided (owner) |
| Labs: Python 3.14, Postgres, small local models | Decision: each course carries its lab setup as data, as container images; the engine runs what it names in Docker or Podman | Decided (owner) |
| Accepted weeks were 6,000 to 8,900 lines; the target is 2,500 a document plus Answers | Decision: the line target is a ceiling, never a floor (owner, 2026-11-17): a document holds at most its target and ends when its content is done; concise writing under the word limits; checks enforce it | Decided |
| Agents as fresh sessions on Codex and Claude Code | Done before (the repo engine's reviewer; study_master on Codex). Test T3 after stage 5 | Planned |
| Word limits on the first try; a week in half a $20 window | Tests T1 and T2 after stage 5 (brief) | Planned |
| Fixes converge without the owner | Stop rule: first proof week clean by session 18 | Planned |

## New risks

| Why it could fail | Plan change, stop rule, or accepted |
| --- | --- |
| Rules change mid-build (the repo engine lost about 40 hours redoing weeks) | Plan change: rules freeze after stage 5; new rules wait for round 2 unless the owner calls one urgent |
| Checks fight the templates (study_master's judges failed text its own templates required) | Plan change: every check for a rule the accepted weeks followed (structure, connection, real code, taught before used) passes all 30 of them before it is used; checks for the new rules (lines, sentence and concept words) are tested on hand-marked examples instead (owner, 2026-11-16) |
| Fixes never converge, or usage blows up, found too late | Stop rules below |
| The owner finds issues the checks missed | Plan change: each becomes a check or a Reviewer rule, and that week is remade |
| The engine grows like study_master's | Accepted: no code cap; the session limit and stop rules guard it (owner) |

## Out of scope

- The Scout and the Designer, and research for any course.
- Package types other than Build & Ship, and every course except AI Engineering.
- Capstone weeks.
- Fable's full website, the tutor, spaced review, re-plans and the map view.
- Tailoring from a learner's past results; staying one package ahead of a real learner.
- Setup for non-coders, and packaging for Windows and Mac (round 1 runs on the owner's Linux machine).
- The time limits (goals 5 to 8 and goal 12's time part).

## Stop rules

- When the work reaches the size limit and is not done, it stops. The owner can extend it only if every open item
  is a true must-have and no unknowns are left.
- If the first proof week (W03) isn't delivered clean by session 18, stop and reshape. (Planning, 2026-11-16: it was
  session 10, but this pitch's own estimates for what W03 needs add up to about 13 sessions.)
- If any proof week uses more than one full five-hour window of the $20 plan, stop and reshape.
- If the visualizations pass 6 sessions, stop and reshape.

## Decision

Go (owner, 2026-11-16). The proof weeks are the shortest path to the first goal: one clean week, then every week clean.

## Approval

The owner approved this pitch on 2026-11-16. Reopened the same day for container support (size limit 30), and again for the learner's own Practical runs and the accepted-weeks rule (must-haves 18); approved again on 2026-11-16. Reopened from planning for the W03 stop rule (session 10 to 18), under the
owner's delegation of stage 5 and 6 decisions; approved on 2026-11-16. The owner made the line target a ceiling, never a floor, on 2026-11-17, after W03 passed the token stop rule padding its lessons to reach the floor (pitch-5).

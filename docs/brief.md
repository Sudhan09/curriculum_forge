# Discovery brief for curriculum_forge

Owner: Hari
Date: 2026-11-16

## The ask

The owner wants one engine that plans a course for any subject and any learner, and writes every study package of
that course clean, sized and tailored to the learner. Two earlier projects each solved half of this.
study_master had the right aim (any subject, any learner, full adaptability) but never delivered a clean package on
a real model. The repo engine delivered 30 of 30 AI Engineering weeks clean, but one week took about four hours and
about half of a top AI plan's five-hour window. curriculum_forge must keep study_master's aim and the repo engine's
reliability, at least ten times cheaper, so a learner on a $20 AI plan can use it. Round 1 proves this on five
weeks of the owner's AI Engineering course before anything else is built.

## Launch note

**curriculum_forge 1.0.** Tell it what you want to learn, and it researches the subject for as long as it needs,
then plans your whole course: from Piano basics to a PhD, fitted to your hours, your goal and your computer. Type
"generate package 1", and five agents write, tailor and check each package until it is clean. Every concept comes
with a visualization researched for that subject, and every package builds directly on the one before. Every
package arrives with zero issues, and a week of study fits inside half of one five-hour window of a $20 AI plan.
It is free, open source, in English, and everything stays on your own computer.

## Questions and answers

| Question | Answer |
| --- | --- |
| Why trust "zero issues"? | Every finding of any size blocks delivery. An independent Reviewer checks every package, and the owner reads all five proof weeks before round 1 passes. |
| Can a $20 plan really make a week? | Not proved yet. That is the riskiest guess; test T2 measures it after stage 5. The target is at most half of one five-hour window. |
| What if the plan's limit runs out mid-package? | The loop pauses, keeps its finished work, and resumes after the reset. Nothing is delivered half-done. |
| What if a section keeps failing? | The engine keeps fixing it by itself, and rewrites a stuck section from scratch. It never hands the problem to the learner or the owner. |
| Will it be as good as the owner's accepted weeks? | The five proof weeks are made without seeing their accepted versions, then the owner reads each beside its accepted week. |
| Does it work for subjects without code? | Not in round 1. Later rounds cover all 16 courses and six package types; each idea's own example (a phrase, a notation, a worked step) takes the place of code. |
| Why five agents and not one? | Each has one job: research, plan, write, tailor, review. Each starts fresh with only what its step needs, which keeps usage low. |
| Is any old code reused? | No. Only knowledge carries over: the goals, the 30 accepted weeks, the course plans, the approved templates, the visualization specs and the lessons from both projects. |

## The people

- **The owner** builds curriculum_forge, decides every rule, and is its first learner (the AI Engineering course).
- **Learners worldwide** will use it after the open-source launch. Each one pays only for their own AI plan.
- **Who pays:** nobody pays for curriculum_forge; it is free. Each learner's AI plan pays for the model calls.
- **Who can stop it:** the owner; the AI plans' usage limits and terms.

## Past events

- **The repo engine's week 27** took 3 h 48 min to finish and used about half of the owner's top plan's five-hour
  window. The owner waited, then hit the plan's limit and waited 3 more hours before work could go on. One week
  cost about seven hours. On a $20 plan the same week would take several days.
- **The repo engine's record:** 30 of 30 packages (W01-W27, PF-1 to PF-3) delivered clean; over 1,500 findings
  closed before delivery; 2 waived; 1 question to the owner. Its cost came mostly from one long session rereading
  about half a million tokens at every step (about 70% of the cost), the AI doing jobs code could do, and tools
  and knowledge rebuilt every week.
- **study_master** delivered packages with issues, or stopped and asked the owner to fix them (the owner's words).
  Its live week-1 runs held 120 to 190 problems each; 22 Claude Opus rehearsals cost about $435 and delivered 0.
  Its writing was fast (a week's prose in about 2 minutes); its judge and repair loops never converged.
- **study_master's rules fought each other:** a small test plan stretched one concept to 234 words to reach its line
  count, and 90% of its saved sections break the 20-word sentence rule.
- **study_master's Scout** took 400 to 1,800 seconds a level, and 53% of its kept sources were off-topic.

## Word list

| Word | Meaning |
| --- | --- |
| curriculum_forge | The product. "Study Forge" is not used. |
| The forge | The one AI-tool skill that runs the five agents in order, started by commands such as "generate package X". |
| Agent | One of the five: Scout, Designer, Package Maker, Coach, Reviewer. |
| Scout | The agent that researches a subject and maps every skill it needs, level by level, with quoted sources. |
| Designer | The agent that turns the skills into a curriculum of packages and plans each topic's visualizations. |
| Package Maker | The agent that writes a package and runs its code. |
| Coach | The agent that knows the learner: it tailors each package before delivery, then tutors, runs spaced review and re-plans after. |
| Reviewer | The independent agent that judges a package's quality in a fresh, read-only session that never saw the writing. |
| Learner | A person studying a course. The owner is the first learner. |
| Subject | What a learner studies, named at the start. |
| Course | One learner's study of one subject. |
| Curriculum | A course's full plan: its levels, chapters and packages, in order. |
| Level | One of up to 5 depths: basics, working knowledge, solid independent practice, advanced specialist, expert or research. |
| Skill | One thing a learner can do, with its sources, prerequisites and practice. Never the AI-tool piece (that is "the forge"). |
| Skill map | The Scout's skills for one level. |
| Grouping | Skills grouped topic, then pattern, then smaller pattern, from evidence; or "no grouping" with the reason. |
| Package | One study unit of 1 day to 1 month, sized by its study days. |
| Package type | One of six shapes: Performance, Guided, Mastery & Recall, Build & Ship, Research, Project Studio. |
| Template | The outline file a package type follows. Goal 21's "Template 1" is the Build & Ship package type. |
| Document | One file of a package: Theory, Practical or Answers. |
| Concept | One teaching unit in Theory: at most 500 words of prose, with no minimum, and up to three ideas, each followed by its code or example. |
| Part | One section of a Practical, built in 2 to 4 steps. |
| Study day | A day the learner studies; each document holds at most 500 lines for it, and fewer when its content is done. |
| Special weekend day | A weekend study day with the package type's weekend parts; it holds 350 lines. |
| Visualization | A still or stepped picture that makes one relationship clear, fed by a real recorded run or, for a still, a cited source. |
| Connection | How a package builds on the one before: what it reuses, what changes, how to connect it, and how to check it. |
| Contract | Something built once and reused by later packages, such as the learner's own client library. |
| Thread | A long line of work running through the whole course, step by step. |
| Issue | Any finding of any size from a check or the Reviewer. Any issue blocks delivery. |
| Clean | A package with zero issues. |
| Check | A test of a map, plan or package. A code check runs without a model; a model check asks a model. |
| Usage window | A plan's five-hour usage allowance. |
| Proof weeks | The five accepted AI Engineering weeks remade in round 1: W03, W08, W13, W20 and W25. |
| Round | One trip through the seven design stages, ending with one version. |

## Goals

Round 1:
1. Deliver the five proof weeks clean, made on a $20 plan with GPT-6.1 Luna, each using at most half of one
   five-hour window.
2. Run the whole package loop with no manual step: Package Maker, Coach, Reviewer, fixes, delivery, next package.
3. Meet every goal from the owner's list that a Build & Ship week needs: lines, words, tone, templates,
   visualizations and connection.

The product, in later rounds (the owner's 32 goals in full are in agreed.txt, Part B):
4. Scout and Designer research and plan any subject with full rigor (agreed.txt A10, A15).
5. One engine covers all 16 courses and six package types, with nothing rebuilt per course.
6. Every learner adaptation: hours, parts, style, pace, machine and weekend settings.
7. The tutor, spaced review, the map view and the website, built by Fable in the leetcode-claude look.
8. All 57 AI Engineering weeks, then packages for the other 15 courses (V2), then the open-source launch.
9. Speed: the time limits of goals 5 to 8 and 12, last in the owner's order.

## Non-goals

- Packages in languages other than English.
- Payments, sign-ups or user accounts.
- In round 1: Scout, Designer, package types other than Build & Ship, other courses, the full website, the tutor,
  the map view, capstone weeks, and the time limits. Each comes in a later round.

## Needs

Round 1:

| Need | Pass test |
| --- | --- |
| N1 The five proof weeks are clean. | The owner reads W03, W08, W13, W20 and W25 and finds zero issues in each. |
| N2 A week fits a $20 plan. | Each proof week, made on a $20 ChatGPT plan with GPT-6.1 Luna, uses at most 50% of one five-hour window by the plan's usage meter. |
| N3 The loop runs itself. | One "generate package" command per proof week leads to a delivered package with no owner action between agents. |
| N4 Nothing is delivered with an issue. | A package with any open finding is never delivered: a planted finding in a test package stops delivery, and the engine fixes it by itself. |
| N5 The engine never asks the owner to fix a package. | Across the five proof weeks, zero questions to the owner about package content. |
| N6 The proof is honest. | The engine's inputs for a proof week contain none of that week's accepted text: a search of every input for its accepted sentences finds none. |
| N7 Lines per study day. | Each Theory and Practical document of a week has 2,375 to 2,625 lines; the Answers hold every answer in full, never padded. |
| N8 Word limits. | Zero sentences over 20 words; zero Theory concepts over 500 words; zero Practical paragraphs over 100 words (code, output, tables, diagrams, headings, bullet items and short instructions excluded). No limit has a minimum. |
| N9 Tone. | Every document passes the tone checks for the five skills (teach, unslop, how, why, bro), and the owner's reading finds no tone issue. |
| N10 Templates. | Theory concepts follow the approved Theory template, Practical Round 1 follows the approved Practical template, and the other rounds and the Answers follow Build & Ship. |
| N11 Connection. | Each week starts from the previous week's real work and says what is reused, what changes, how to connect it and how to check it; nothing is used before it is taught. |
| N12 Visualizations. | Every topic has the main visualization (and helper) pictures.md names; every shown value matches its recorded run. |
| N13 Real code. | Every code sample and output shown is from a real run that the engine replays and matches. |
| N14 Pause and resume. | Stopped at a plan limit mid-package, the loop resumes after the reset and finishes with no finished step lost. |
| N15 Two tools. | The forge runs the same way on Claude Code and on Codex. |
| N16 Independent review. | The Reviewer runs in a fresh read-only session that never saw the writing, on the same plan. |
| N17 Private by default. | Course files and progress stay on the learner's computer; only model calls leave it. |

Later rounds (each gets its pass tests in its own round): Scout rigor (A10), the Designer's curriculum and
visualization plan (A15), all 16 courses and six package types, every learner adaptation, the Coach's tutor and
spaced review, the map view, the website, one package ahead of a real learner, all 57 AI Engineering weeks, V2's
15 courses, easy setup on Windows, Mac and Linux, and the time limits.

## Quality needs

| What happens | Conditions | What the system must do | Number that proves it |
| --- | --- | --- | --- |
| A week is made | A $20 ChatGPT plan, GPT-6.1 Luna | Finish the week clean | At most 50% of one five-hour window |
| A package is delivered | Any course, any package | Deliver it only when clean | 0 issues in every delivered package |
| The plan's limit is hit mid-package | Usage runs out | Pause, keep finished work, resume after the reset | 0 finished steps redone |
| A learner's course is stored | Always | Keep it on the learner's computer | 0 course or progress files sent anywhere except model calls |
| A package is made (later rounds) | The live model | Meet the owner's time limits | A month in 20 min, a week in 5 to 10, a day in a few minutes |

## Success measures

| Goal | User action that shows progress | Number to track |
| --- | --- | --- |
| Clean packages | A learner opens a delivered package | Share of delivered packages with zero issues (target 100%) |
| Low usage | A learner generates a week | Share of one five-hour window of a $20 plan used per week (target at most 50%) |
| Learners stay | A learner keeps studying | Share of learners still studying after their fourth package |

## Risks and guesses

| Guess | Risk | How much the plan depends on it | Proof today | Test plan or result |
| --- | --- | --- | --- | --- |
| Luna meets the word limits on the first try | Can we build it | High | Low: 90% of study_master's old sections break the 20-word rule | T1 after stage 5: 10 sample concepts, count first-try passes |
| A clean week fits in half a $20 window | Can we build it; fits money limits | High | None | T2 after stage 5: one measured part, projected to a full week |
| The forge runs the same on Claude Code and Codex | Can we build it | High | Low | T3 after stage 5: one tiny skill on both tools |
| Fixes converge to clean without the owner | Can we build it | High | Medium: the repo engine did it, at high cost | Shown by the proof weeks |
| Rigorous Scout research fits a $20 plan | Can we build it | Medium (later rounds) | Low: study_master's Scout was slow and off-topic | After stage 5: one Scout level on one course |
| A non-coder can set up the forge | Can people use it | Medium (later rounds) | None | After stage 5: a setup walk-through on a fresh Windows machine |
| Storing quoted pages and automating AI plans is allowed | Fits legal limits | Medium | None | After stage 5: read the sources' and the AI plans' terms |
| Learners want a free, rigorous course planner | Will people want it | Medium | Low: one learner (the owner) | The owner studies with it first; the success measures after launch |

## Limits

- **Deadline:** none for now. Quality first; the proof weeks decide readiness.
- **Money:** the owner's own AI plans. Proof weeks on a $20 ChatGPT plan.
- **Tools:** the most efficient language for each part, none banned; the forge runs on Claude Code and Codex.
- **Process:** nothing is built until the owner types "execute"; stages 1 to 5 only plan, and every test waits
  until stage 5 is approved; the owner is asked for changes before the stage 6 build loop.
- **Openness:** private until V2 is finished, then free and open source.
- **Rules:** never deliver a package with an issue; nothing guessed (every number from the learner, a measurement
  or a cited source); every source true and quoted; the owner's order of work (one clean week, then the goals, then
  speed); code comments at most two lines; checks beat the model before replacing it (goals 31 and 32).

## Open questions

| Question | Who can answer | Answer or owner's choice |
| --- | --- | --- |
| The Coach's job in round 1, with no learner results in the proof weeks | Owner | Carried to shaping |
| How the owner sees visualizations before the full website exists | Owner | Carried to shaping |
| The language for each part | Owner, with the architect | Carried to high-level design |
| Links between courses | Owner | Undecided, not banned |
| Hosted servers | Owner | Undecided, not banned |
| Whether the owner's AI Engineering course goes public | Owner | Decided at launch |
| The setup time target on Windows, Mac and Linux | Owner | Carried to the round that builds setup |

## Ideas for later

- Rust for the toolbox the agents call (checks, sizing, assembly), TypeScript for the website, plain written
  instructions for the forge and the agents; Python only inside lessons that teach it.
- Each agent starts fresh with only what its step needs; plain code does every computable job.
- Course-level work (research, plan, visualization plan, helper tools) is made once and reused by every package.
- Cheap code checks run before any model check; the Reviewer re-checks only what a fix changed.
- A stuck section is rewritten from scratch instead of patched again.
- One package ready ahead of a real learner; batches only for test courses.

## Approval

The owner approved this brief on 2026-11-16. The owner raised the Theory concept limit to 500 words, with no
minimum, on 2026-11-16 (brief-2). The owner made the line target a ceiling, never a floor, on 2026-11-17, after W03 passed the token stop rule padding its lessons to reach the floor (brief-3).

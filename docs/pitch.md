# Pitch for curriculum_forge

Owner: Hari
Date: 2026-11-26
Discovery brief: [brief.md](brief.md) (brief-4)

## Problem

The owner can turn only one course into clean packages and videos, because both working systems are hard-wired to
it. forge's own engine, built separately, never delivered a clean week. Example: the weekly engine delivered Weeks 7
to 14 in about nine hours, while forge's W03 failed twelve runs.

## Size limit

40 build work sessions (owner, 2026-11-26).

## Solution

Two copied systems side by side in the forge repo, joined by a small forge core, with the Scout and Designer in front.

```text
learner ─► Scout ─► skill map ─(owner approves)─► Designer ─► curriculum ─(owner approves)─►
           forge core: course folder + phase record
             ├─► Package Maker (copy of the weekly engine: orchestrator + package_generator thread)
             │       package N accepted and reviewed ──┐
             └─► Video Maker (copy of the video pipeline: boss + 4 agent threads) ◄┘ makes package N's videos
                                                         while package N+1 is written
```

- **Scout and Designer.** Each is one agent on Opus 5.5 at xhigh, working from its written rules and templates. Code
  checks only what must be exact: skill-file headings, links, no prerequisite loops, and the curriculum's Quality Seal.
- **Package Maker.** The weekly engine as of 17 November, copied with its tests. Its flow is plan, write, examine,
  merge, one repair, close, accept, then the orchestrator's review. It runs gates G1 to G9 and G11, the record and the
  concept maps. Course facts move from code into the course folder. The finder, website and picture steps are left
  out, so it writes raw packages. One new gate matches front-end pages by browser frames.
- **Video Maker.** The video pipeline and its create_video skill, copied with their tests. Lessons are read from
  forge's packages, units come from the curriculum, and topic scores come from the learner's quiz levels and earlier
  packages. Its look, voice, agents, checks and stops are unchanged.
- **Forge core.** It holds one course folder per course and a phase record: the approvals, and the package-to-video
  hand-off events.

## Must-haves

Estimated sessions in brackets; 23 of the 24 allowed (60% of 40).

- Clean start: old forge code to a retired folder, and a Python project holding the two programs side by side. (1)
- Package Maker: copy the engine and its tests, make it global, drop the finder, website and pictures. (4)
- The front-end frame gate: a hidden browser on a controlled clock, with stills and frame strips matched to the
  recorded run. (2)
- Video Maker: copy the pipeline, its skill and its tests; make the readers, units, scoring, tags and folders global. (5)
- Scout: its rules, the quiz, the depth table and the skill template, plus the skill-file checks. (2)
- Designer: its rules, the five templates, the Quality Seal check and the theory-or-practicals marking. (2)
- Phase chain: the phase record, the two approvals, one package_generator thread per course, and videos starting
  after each acceptance. (2)
- Tests T1 to T3 from the brief. (1)
- Proof run: the front-end course planned in full; three packages and all their videos made clean. (4)

## Nice-to-haves

- ~ A running learning record per learner, so scoring a unit takes seconds.
- ~ Packages 4 onward of the proof course.
- ~ Practical-only packages.

## Risky parts

| Risky part | Decision, cut, or quick test | Result |
| --- | --- | --- |
| Motion pages run on their own clocks, so frames may differ run to run | Quick test T1 after stage 5: one small animated page under a controlled clock, drawn twice and matched | Pass (2026-11-26): four draws of a page with a CSS animation, a CSS transition and a canvas loop matched at every one of 8 frames (infinite dB); a 100 ms shift scored 16.6 to 26.8 dB during the motion. Chrome's DevTools virtual time alone did not hold the animations (17 to 22 dB between two identical draws); a clock injected into the page, with every Web Animation paused and set from it, did |
| Course ties run through the engine's code and data (weeks.yaml, concept maps, the runner, the 2.4 GB of reference builds) | Decision: copy the code and tests only; course data lives in the course folder; T2 checks one tie removed | Pass (2026-11-26): the engine at `1413aa3e` gave 247 passes and 2 failures at its pin; with its code in one folder and `REPO` taken from the working directory, a course folder, 248 of 249 tests gave the same result. The one change was a G12 test (dropped in forge) whose error message was cut by the longer temporary path |
| The video readers expect AI Engineering file layouts | Decision: forge's packages use the same templates, so one reader serves every course; T3 reads a package with no course name in code | Pass (2026-11-26): a reader with no course name, taking course, unit and kind fields and file names from a unit entry, returned the same text as the original reader for Week 6's Concept 3, Practical Round 0 and Round 1 Part 2 (6,241, 9,752 and 7,615 characters) |
| Topic scores counted earlier AI Engineering weeks "for this owner" | Decision: scores come from the Scout's levels and the learner's earlier packages in the course | Decided |
| Agents must be visible threads, never headless | Decision: the same thread tools the two skills use today | Decided |

## New risks

| Why it could fail | Plan change, stop rule, or accepted |
| --- | --- |
| The originals keep changing, and forge's copy goes stale | Accepted: copy at a named commit and record it; later changes are pulled in on the owner's word |
| The proof course needs a tool the runner can't hold (a bundler, a WebGL library) | Stop rule below; supply-chain rules apply to every tool |
| Globalizing breaks behaviour the owner relies on | The copied tests must pass before and after each change |
| The Scout's map or the curriculum is weak for a motion course | The owner approves both before any package is written |

## Out of scope

- Non-coding subjects (version 2), and the 16 trial courses.
- Pictures or a website in packages; a Coach; a separate Reviewer.
- The run-every-block check G12, which is off in the owner's engine from Week 15.
- Open source, setup for other machines, cost caps and speed targets.
- Any change to ai_eng_canonical or concept_shorts.

## Stop rules

- When the work reaches the size limit and is not done, it stops. The owner can extend it only if every open item is a
  true must-have and no unknowns are left.
- If T1 fails, stop and reshape the front-end code proof before building it.
- If the copied engine or pipeline still fails its own copied tests after two sessions of globalizing, stop and reshape.
- If 20 sessions are used before both programs pass their tests on a second tiny test course, stop and reshape.
- If the proof course needs a tool the runner can't hold after two sessions, stop and reshape.
- If a proof package needs the owner to fix its content, stop and rethink.

## Decision

Go (owner, 2026-11-26). Both systems already deliver; copying them is the shortest path to clean packages and
videos for any coding course.

## Approval

The owner approved this pitch on 2026-11-26 (pitch-6).

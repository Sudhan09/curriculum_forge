# Software design status for curriculum_forge

Owner: Hari
Round: 1.0.0 (redesigned from stage 1 on 2026-11-26)

The /software-design skill keeps this file. Each stage marks itself approved here when the owner approves it.

| Stage | Command | Doc | Status | Approved on |
| --- | --- | --- | --- | --- |
| 1 Discovery | /software-design-discovery | docs/brief.md | Approved | 2026-11-26 |
| 2 Shaping | /software-design-shaping | docs/pitch.md | Approved | 2026-11-26 |
| 3 High-level design | /software-design-hld | docs/design.md | Approved | 2026-11-26 |
| 4 Low-level design | /software-design-lld | docs/low-level-design.md | Approved | 2026-11-26 |
| 5 Planning | /software-design-plan | docs/plan.md | Approved | 2026-11-26 |
| 6 Build loop | /software-design-build | The plan's progress log | Reopened | |
| 7 Closure | /software-design-closure | CHANGELOG.md | Not started | |

Status values: Not started, In progress, Waiting for approval, Approved, Reopened, Stopped.

Inputs agreed before the round: agreed.txt (grounds and the owner's 32 goals, 2026-11-16).

## Decisions at the gates

| Date | Stage | Decision | Note |
| --- | --- | --- | --- |
| 2026-11-16 | 1 Discovery | Brief approved (v1, tag brief-1) | Round 1 covers only the five AI Engineering proof weeks; all tests wait until stage 5 is approved |
| 2026-11-16 | 2 Shaping | Go; pitch approved (v2, tag pitch-1) | Size limit 29 sessions, must-haves 17; engine drives the loop; MCP is round 1's front door; warehouses are plain folders |
| 2026-11-16 | 2 Shaping (reopened from stage 3) | Pitch changed and approved (v3, tag pitch-2) | Labs run in containers (Docker or Podman) in round 1; size limit 30, must-haves 17.5 |
| 2026-11-16 | 2 Shaping (reopened from stage 3 review) | Pitch changed and approved (v4, tag pitch-3) | "Run my code" added (must-haves 18 of 30); the no-false-alarm rule covers only rules the accepted weeks followed; T2 is a hard gate after stage 5 |
| 2026-11-16 | 3 High-level design | Design approved (v5, tag design-1) | One Rust program with a TypeScript reading page; agents work in staging folders; all 14 of Sol's review findings handled, the usage gap left to T2 |
| 2026-11-16 | 3 High-level design (reopened from stage 4) | Design changed and approved (v6, tag design-2) | Rebased on the repo engine's method plus Fable's and Astra's research: preparation one package ahead, a certificate, admission in code, commit, at most three tailoring attempts, delivery with no model call; the repo's missing checks added with no overlaps; the folder map moved to crates/ |
| 2026-11-16 | 4 Low-level design | Low-level design approved (v6, tag low-level-design-1) | One crate per module with a boundary test; orders capped (12 rounds, 3 orders, 3 sessions per writing action), no pause after commit, a delivery reserve; Sol's review (8 findings) and re-check (3 findings) all fixed; goal 20 left without a check for now (owner) |
| 2026-11-16 | 2 Shaping (reopened from stage 5) | Pitch changed and approved under the owner's delegation (v7, tag pitch-4) | The W03 stop rule moves from session 10 to 18: the pitch's own estimates put W03's needs near 13 sessions |
| 2026-11-16 | 5 Planning | Plan approved under the owner's delegation (v7, tag plan-1) | 103 cards in 13 main tasks, W03 first; about 25 of 30 sessions; Sol's review (12 findings) and re-check (3 new) all handled; T1 to T3 are gates before the loop |
| 2026-11-16 | 3 High-level design (reopened from stage 6) | Design changed and approved under the owner's delegation (v8, tag design-3) | The owner banned headless sessions for the engine and the build; agents became fresh helpers in the learner's open window, taking jobs over MCP (owner's choices); N14 now needs one "continue" after a plan reset |
| 2026-11-16 | 4 Low-level design (reopened from stage 6) | Low-level design changed and approved under the owner's delegation (v8, tag low-level-design-2) | The job desk replaces the AI tool adapters: job files shared by the MCP server and the background job, next_job and submit_job (nine operations), the desk folder, usage read from the tools' local logs; Sol's review (16 findings), re-check (5) and closure all handled |
| 2026-11-16 | 5 Planning (reopened from stage 6) | Plan changed and approved under the owner's delegation (v8, tag plan-2) | Cards rewritten for the job desk and window tests; calibration scores Sol's saved replies; the delegate builds every card in its own chat with the same checks, and starts no headless session |
| 2026-11-16 | 3 High-level design (reopened from stage 6) | Design changed and approved under the owner's delegation (v9, tag design-4) | forge keeps its own small MCP server in place of the official kit (rmcp): about 65 fewer crates and no async runtime; found by Sol's M1 review |
| 2026-11-16 | 1 Discovery (reopened from stage 6) | Brief, low-level design and plan changed on the owner's word (v10, tags brief-2, low-level-design-3, plan-3) | The owner raised the Theory concept limit from 100 to 500 words, with no minimum; sentences stay at 20 words and Practical paragraphs at 100 |
| 2026-11-17 | 2 Shaping (reopened from stage 6) | Pitch, brief, design, low-level design and plan changed on the owner's word (v11, tags pitch-5, brief-3, design-5, low-level-design-4, plan-4) | W03 on Luna passed the 24 million token stop rule padding its lessons to reach the line floor; the owner made the line target a ceiling, never a floor, and the target counts weekdays only (goal 3) |
| 2026-11-17 | 3 High-level design (reopened from stage 6) | Design, low-level design and plan changed on the owner's word (v12, tags design-6, low-level-design-5, plan-5) | Sol found 34 problems in W03's eighth delivered run that Luna's Reviewer had passed; the owner chose "Sol reviews, Luna writes": the judging jobs go to a Sol helper type through FORGE_JUDGE_AGENT |
| 2026-11-17 | 3 High-level design (reopened from stage 6) | Design, low-level design and plan changed on the owner's word (v13, tags design-7, low-level-design-6, plan-6) | W03's eleventh run paused after Luna wrote its code nine times; the owner chose "use Sol at xhigh": the window, and so every job, runs on GPT-6.1 Sol at xhigh |
| 2026-11-26 | 1 Discovery (reopened from stage 6) | Brief rewritten and approved (tag brief-4) | forge copies the weekly engine and the video pipeline and makes them global; four phases (Scout, Designer, Package Maker, Video Maker); v1 is coding courses only, proved on a front-end motion-design course with the owner as learner; no cost cap |
| 2026-11-26 | 2 Shaping | Go; pitch rewritten and approved (tag pitch-6) | Size limit 40 sessions, must-haves 23 of 24; the two copied systems side by side, joined by a small forge core; six stop rules, T1 to T3 after stage 5 |
| 2026-11-26 | 3 High-level design | Design rewritten and approved (tag design-8) | Two copied programs side by side plus forge core; one Git repo per course; a Course seams table for every tie; acceptance revisions (D6); first video per kind per course (D4); Astra's review (9 findings) all fixed |
| 2026-11-26 | 4 Low-level design | Low-level design rewritten and approved (tags low-level-design-7, design-9) | One uv project with three packages and one allowed-edge list; the unit plan fields table feeds the copied engine; accept reconciles and revise is the one refreeze writer; Astra's review (8 findings) all fixed; the design's "workspace" wording became "project" |
| 2026-11-26 | 5 Planning | Plan rewritten and approved (v14, tags plan-7, low-level-design-8) | 72 cards in nine main tasks, M0 (T1 to T3) first, then a walking skeleton through every part; about 24 of 40 sessions; Astra's review (7 findings), re-check (6) and third check (4) all fixed; the import-cycle rule skips the copied video program (owner); a card may fix a copied test its change breaks, never weakening it |

## Earlier rounds

| Round | Closed on | Change log entry |
| --- | --- | --- |
| | | |

# Plan for curriculum_forge

Owner: Hari
Date: 2026-11-26
Brief: [brief.md](brief.md) (brief-4)
Pitch: [pitch.md](pitch.md) (pitch-6)
High-level design: [design.md](design.md) (design-9)
Low-level design: [low-level-design.md](low-level-design.md) (low-level-design-8)
Status: Approved

## The owner's rules

1. Work on one sub-task at a time, in the order of the plan. Never skip ahead, jump between tasks, or work on two at once.
2. Start the next sub-task only after the current one is done, which means its check passes.
3. Commit after every sub-task.
4. Push after every main task.
5. Change the plan only with the owner's yes.

## Start of every session

1. Read AGENTS.md, then this plan from the top.
2. Read the last 20 commits in the git history and the progress log at the end of this plan.
3. From M1.3 on, run `scripts/originals.sh` if `.cache/originals/` is missing. Then run `scripts/check.sh all` in the background. From
   M1.2 on, this is the start script and the end-to-end check together.
4. If anything is broken, fix it before any new work.
5. Work on the sub-task marked Now.

Every run longer than about a minute (the test suites, a browser run, a render) runs in the background, by the
owner's rule.

## Before an unattended run

| Question | Answer |
| --- | --- |
| What does done look like? | Every sub-task check and every main task check passes, and `forge proof` on the proof course shows every threshold met |
| How does the agent check its work? | The standing checks after every sub-task, the card's own check, and the end-to-end check |
| What may it touch? | Only the paths on the current card, plus any copied test its change breaks, edited only to follow a moved name or path and never to weaken a check; each such edit is named in the progress log. The originals are read only, through the clones `scripts/originals.sh` makes. Course repos live in temporary folders, except the proof course in `~/courses/<slug>` and its folder on the drive, in M8 |
| What stops it? | A check that fails three fixes in a row, a stop rule below, a question only the owner can answer, a tool younger than 14 days or flagged by OSV, or a change the design docs don't cover |
| Where does the result go, and who signs off? | Each sub-task is a commit on `build`; each main task is pushed to `origin build`. GPT-6.2 Astra at xhigh then reviews the pushed main task, read only, against the design docs, in a delegated task. The owner tries it as its block says, and a problem becomes a new sub-task with the owner's yes. M8 runs in the owner's agent threads, never unattended |

## Stop rules

| Stop when | Then |
| --- | --- |
| The work reaches the size limit, 40 sessions, and is not done | Stop. The owner can extend it only if every open item is a true must-have and no unknowns are left |
| T1 fails | Stop and reshape the front-end code proof before M2 |
| A copied program still fails its own copied tests after two sessions of globalizing | Stop and reshape |
| 20 sessions are used before M5's main check passes | Stop and reshape |
| The proof course needs a tool the runner can't hold, after two sessions | Stop and reshape |
| A proof package needs the owner to fix its content | Stop and rethink |
| A check still fails after three fixes in a row (the plan's own) | Mark the card Owner and ask |
| A card needs a change the design docs don't cover (the plan's own) | Mark the card Owner; change the docs first, with the owner's yes |
| T2 or T3 fails (the plan's own) | Stop and go back to the low-level design with the owner |

## Before the build

The three quick tests from the brief are card M0.1. It runs after this plan is approved and before the build loop
starts. Each test is throwaway code in the scratchpad; its result goes into the pitch's risky-parts table, and the
owner is asked before stage 6 begins.

| Test | Question | Pass |
| --- | --- | --- |
| T1 | Can a motion page's frames be matched run to run? | One small animated page, drawn twice in Chrome with its animations paused and a virtual clock, scores at least 70 dB; a planted 100 ms timing change scores under 70 dB |
| T2 | Does the engine still pass its own tests with a course tie removed? | A scratch copy at `1413aa3e`, with `REPO` taken from a course folder, gives every test the same result as the original at the pin |
| T3 | Can the video reader read a package with no course name in its code? | A reader that takes course, unit and kind fields returns the same text as the original reader for three lessons of one accepted AI Engineering week |

## 1. What this plan builds on

| What | Where it comes from | Used in step |
| --- | --- | --- |
| Must-haves and their pass tests | Pitch, must-haves; brief, needs N1 to N14 | 3, 8, 10 |
| Size limit and stop rules | Pitch: 40 sessions, six stop rules | 7, 9 |
| Risky parts and quick tests | Pitch, risky parts; brief T1 to T3; design, Failures | 4, 6 |
| Main sequence through the parts | Design, main sequence | 2 |
| Every course tie and its replacement | Design, Course seams | 4 |
| Modules, copy scope and public faces | Low-level design 2 and 6 | 2, 4 |
| Dependency rules | Low-level design 3 | 5 |
| Data, unit plan fields and state charts | Low-level design 5 and 5.1 | 4, 5 |
| Errors and settings | Low-level design 7 | 4, 8 |
| Test plan | Low-level design 9 | 8 |
| Starter files and automatic checks | Low-level design 10 | 2, 8 |
| The pinned originals | ai_eng_canonical `1413aa3e`, concept_shorts `554c8a4` | 4 |

Every must-have of the pitch appears here: T1 to T3 (M0), clean start (M1), Package Maker (M1, M3), the frame gate
(M1, M2), Video Maker (M1, M4), Scout (M1, M6), Designer (M1, M6), the phase chain (M1, M7), and the proof run (M8). M5
is the pitch's second tiny course, from its stop rules.

## 2. Walking skeleton

The skeleton is one tiny course, tiny_theory, with one 1-day theory-only unit, going through every part by its real
commands. The Scout's and Designer's files are fixtures. A fixture Theory, with review files that plant one finding and
a repaired Theory, stands in for the writer and reviewers.

```mermaid
flowchart LR
    run([scripts/check.sh e2e]) --> new[forge course new]
    new --> scout[forge scout check, thin]
    scout --> amap[forge approve map]
    amap --> seal[forge design check, thin]
    seal --> plan[forge plan, one theory-only unit]
    plan --> acur[forge approve curriculum]
    acur --> map[concepts draft and check]
    map --> pm[run plan, check, examine, merge, repair, close, accept]
    pm --> rev[pipeline review-package]
    rev --> next[forge next names the video work]
    next --> vm[video-maker units, plan, script check]
    vm --> fr[frames: a sample page captured and compared]
```

| Part | Full design | Skeleton version |
| --- | --- | --- |
| Clean start | The uv project, both programs copied with their tests, the boundary test | The same, in full |
| Scout | An agent with the quiz, the report and skill files; the full checks | Fixture learner and skill files; the eight-part check |
| Designer | An agent with five templates; the full Quality Seal | A fixture 1-day curriculum; the template and Package column check |
| forge core | Every event, replay, refreeze, the proof report, doctor | The course repo, the record and approvals, the theory-only unit plan, the video hand-off |
| Package Maker | The engine's whole flow and gates for both kinds of unit, revisions, one writer | The same flow on one theory-only unit: the concept map, one planted finding, one repair, closure on the diff, acceptance and review |
| Frame gate | Expected frames from the sealed reference, checked inside G5 for every page | Capture and compare on one sample page, with the scores kept beside the run; M2 wires them into G5 |
| Video Maker | Plan, script, voice, pictures, scenes, render, checks, judging | Units, plan and the script check; voice and render stay covered by the copied tests |

The end-to-end check, `tests/e2e/test_skeleton.py`, makes tiny_theory in a temporary courses root and runs every
command above in order. It passes when U01 has a create-once acceptance and `package_reviewed` after one closed
condition, `forge next` names U01's video work at the reviewed revision, the video plan lists every concept of U01, and
the sample page's two captures score at least 70 dB. M1.12 adds it as an expected failure, and M1.27, which completes the path, removes that mark.

## 3. Slice map

| Quick tests | Clean start | Scout | Designer | Phase chain | Package Maker | Frame gate | Video Maker | Proof run |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| S0 T1 to T3 | Skeleton: retire, starters, clones, baseline, boundary | Skeleton: thin check | Skeleton: thin check, theory-only plan | Skeleton: record, approvals, thin next | Skeleton: copy, root, theory-only unit, two stages | Skeleton: capture and compare | Skeleton: copy, one reader, units and plan | |
| | | S19 Quiz and skill files | S20 Curriculum and Seal | S21 Replay and next | S1 Engine fidelity | S9 Frames | S11 Pipeline fidelity | S25 Course planned |
| | | | | S22 Proof report | S2 Theory-only units | S10 Frames in G5 | S12 One reader, kinds | S26 Three packages |
| | | | | S23 Doctor and settings | S3 Practical units | | S13 Placement | S27 Their videos |
| | | | | S24 Second course | S4 Dropped features | | S14 Per-course records | |
| | | | | | S5 Tools per course | | S15 The learner | |
| | | | | | S6 Revisions | | S16 Pages and bars | |
| | | | | | S7 One writer | | S17 Drive | |
| | | | | | S8 Package Maker pages | | S18 Videos follow revisions | |
| | | | | | ~ Practical-only packages | | ~ A running learning record per learner | ~ Packages 4 onward |

| Slice | Acceptance check, as given, when, then |
| --- | --- |
| S0 | Given the approved plan, when T1 to T3 run, then each Result cell in the pitch holds Pass with its evidence, or a stop rule fires |
| S1 | Given the engine copied at its pin, when its kept tests run in forge, then each gives its baseline result, and every dropped one is listed with its reason |
| S2 | Given a 1-day theory-only unit, when it goes through the engine, then its brief has no practical prompt and it is accepted with no practical gate |
| S3 | Given a filled 3-day curriculum with practicals, when `forge plan` and `run plan` run, then the brief freezes and G2 and G6 pass with no engine change |
| S4 | Given the trimmed engine, when a unit is reviewed, then no G12, G10, site or picture check runs and no site stage is asked for |
| S5 | Given a SQL practical, when G5 runs from a clean copy, then PostgreSQL starts through `pg.py` and the shown output matches |
| S6 | Given a reviewed unit sent back, when `run revise` runs, then the acceptance moves aside, the unit is accepted again, and a later unit is marked to refreeze |
| S7 | Given a course writer in `forge.json`, when another thread accepts a unit, then the acceptance is refused |
| S8 | Given the Package Maker's pages, when they are read, then they name no course and every path in them resolves |
| S9 | Given a small animated page, when it is captured twice on the virtual clock, then the frames score at least 70 dB |
| S10 | Given a planted 100 ms timing change, when G5 runs, then a numbered condition is raised |
| S11 | Given the pipeline copied at its pin, when its kept tests run in forge, then each gives its baseline result, and every dropped one is listed |
| S12 | Given a lesson line with an unknown kind, when a check reads it, then it fails closed |
| S13 | Given a practical part whose `Needs:` line names concepts 2 and 5, when the video plan is made, then the part plays right after concept 5 |
| S14 | Given a second course, when its first practical video passes, then it waits for the owner's watch |
| S15 | Given a learner profile, when a video brief is made, then it describes that learner |
| S16 | Given a fresh clone, when the sound and word checks run, then they load their bars, and `video-maker exemplar` prints a pinned benchmark |
| S17 | Given a drive with too little space, when a render starts, then it stops before writing, and a partial file never takes the final name |
| S18 | Given a sent-back revision, when a video completion for it arrives late, then it is ignored |
| S19 | Given a quiz of 9 questions, when `forge scout check` runs, then it fails with that fault |
| S20 | Given a curriculum with a topic taught on two days, when `forge design check` runs, then it fails with that fault |
| S21 | Given a stop between review and video start, when `forge next` runs again, then the hand-off is neither lost nor doubled |
| S22 | Given records with known times, when `forge proof` runs, then it reports the overlap of package N's videos with package N+1's writing |
| S23 | Given a skill link that points elsewhere, when `forge doctor` runs, then it names the stale skill |
| S24 | Given tiny_sql, when it runs end to end, then nothing under `src/` changes and no course name is in the code |
| S25 | Given the owner's quiz and choices, when the Scout and Designer finish, then both checks pass and the owner approves the map and the curriculum |
| S26 | Given the approved curriculum, when the Package Maker runs, then U01 to U03 are accepted and reviewed with 0 open conditions |
| S27 | Given each reviewed unit, when the Video Maker runs, then every video has `judge_done` PASS with every sheet point at 4 or more |

## 4. Dependency graph

The plan is one line, and each card depends on the card before it. The real needs between main tasks are these:

```mermaid
flowchart LR
    m0[M0 T1 to T3] --> m1
    m1[M1 Skeleton] --> m2[M2 Frame gate]
    m1 --> m3[M3 Package Maker]
    m2 --> m3
    m3 -->|Needs lines, tiny_sql| m4[M4 Video Maker]
    m3 --> m5[M5 Second course]
    m4 --> m5
    m1 --> m6[M6 Scout and Designer]
    m5 --> m7[M7 Phase chain]
    m6 --> m7
    m7 --> m8[M8 Proof run]
    owner([The owner's quiz, approvals, voice word, watches, Colab sign-in, drive]) -.-> m8
```

Inside M1, the copies come first, with their baseline (M1.3 to M1.6). G12 goes (M1.7), with its branches in the scheduler and `done.py`, and the record reader moves
(M1.8) before the boundary test (M1.9), because both remove import cycles. The frame check (M1.10, M1.11) comes before
the end-to-end check that uses it (M1.12). Then the parts the skeleton crosses come in the order data moves: the course
repo (M1.13), the record (M1.14), the two checks (M1.15, M1.16), the unit plan (M1.17), the engine (M1.18 to M1.24),
the Video Maker (M1.25, M1.26) and the hand-off, which completes the skeleton (M1.27). Every reader of the old week plan moves (M1.19 to M1.22)
before the old plan modules go (M1.22). The graph has no loops.

| Need from the owner | Needed by | Ask by |
| --- | --- | --- |
| The quiz answers, and the depth, hours and package length choices | M8.1 | The start of M8 |
| A yes to the skill map, and a yes to the curriculum | M8.2, M8.4 | When each is shown |
| Any tool the proof course needs that this machine lacks, under the supply-chain rule | M8.3 | When the curriculum names it |
| The voice word for each unit's script lines | M8.6 | The start of M8.6 |
| Watching the first theory video and the first practical video | M8.6 | When each is held |
| The Colab sign-in and the draw switch, and the T7 drive plugged in | M8.6 | Before M8.6 |
| The Vertex AI key: `voice_key` points at the key file already on this machine | M8.6 | Before M8; the build reads only its path |

## 5. Order and main tasks

```mermaid
flowchart LR
    m0[M0 Quick tests, 1] -->|push| m1[M1 Skeleton, 27] -->|push| m2[M2 Frame gate, 2] -->|push| m3[M3 Package Maker, 10] -->|push| m4[M4 Video Maker, 12]
    m4 -->|push| m5[M5 Second course, 2] -->|push| m6[M6 Scout and Designer, 5] -->|push| m7[M7 Phase chain, 5] -->|push| m8[M8 Proof run, 8] -->|push| done([Must-haves built])
```

The order follows the rules: the quick tests first; the skeleton next, with a thin frame check in it; the frame gate in
G5 next, as the one new technique; then the two programs
made global, so the second tiny course passes before the 20-session stop rule; then the Scout and Designer pages and
checks, which the proof run needs; then the rest of the phase chain; and the proof run last.

| Main task | Goal in the owner's words | What exists at the end | How the owner tries it | Sub-tasks | Sessions |
| --- | --- | --- | --- | --- | --- |
| M0 The quick tests | "The three risky parts are proved before any build work" | The results of T1, T2 and T3, with their evidence, in the pitch's risky-parts table | Read the pitch's risky-parts table | 1 | 1 |
| M1 Walking skeleton | "A one-day theory course goes from its skill files to a video plan, with no hand edits" | The uv project with both programs copied and matching their original test results, a thin forge core, a thin frame check, and the end-to-end check | Run `scripts/check.sh e2e`, then open the temporary course it leaves with `--keep` and run `uv run forge status` in it | 27 | 6 |
| M2 The front-end frame gate | "A motion page's code is proved by its frames, and a wrong animation can't pass" | Expected frames frozen from the sealed reference, and G5's page check | Run the page tests, then plant a 100 ms change in the sample page and watch G5 raise a condition | 2 | 1 |
| M3 The Package Maker, made global | "Any coding unit, theory only or with practicals, goes through the engine's own flow" | The engine with no AI Engineering ties: unit plans for both kinds, tools per course, revisions, one writer, and its skill pages | Run a filled practical unit through plan, accept and review, then send it back with `run revise` and watch the later unit get marked | 10 | 3 |
| M4 The Video Maker, made global | "Any course's accepted package gets the same videos, checks and stops as today" | The pipeline with no AI Engineering or LeetCode ties: kind fields, placement, a watch record per course, the learner in the prompts, the skill pages | Run `video-maker units` and `plan` on tiny_sql's accepted unit; look at the plan's practical places and the first-video hold | 12 | 4 |
| M5 A second tiny course | "A course forge has never seen runs with no code change" | tiny_sql runs through every reader, both programs' checks and the video plan; no course name anywhere in `src/` | Run `scripts/check.sh e2e`, which now runs both tiny courses | 2 | 1 |
| M6 The Scout and the Designer | "The Scout places me and maps the skills; the Designer writes the curriculum; code checks both" | The two agents' pages, the full skill-file and quiz checks, and the full Quality Seal check | Run `forge scout check` and `forge design check` on planted bad files and read the faults | 5 | 2 |
| M7 The phase chain | "Each phase starts only after the one before it, a stop never loses work, and one report shows the proof" | `forge next` in full, the saved evidence, the proof report, `forge doctor` with the skill links, and the settings test | Stop a tiny course between review and video start, rerun `forge next`, then run `forge proof` and `forge doctor` | 5 | 2 |
| M8 The proof run | "My motion-design course is planned in full, and its first three packages and all their videos are clean" | A course repo for the front-end motion-design course: skill map, curriculum, three accepted and reviewed packages, and every video passed | Take the quiz, approve the map and the curriculum, watch the first theory and first practical videos, then read `proof.md` | 8 | 4 |

Sub-task count: 72. Size limit: 40 sessions. The cards come to about 24 sessions, T1 to T3 included:
60% of the limit, the pitch's cap for must-haves.

## 6. Standing checks

These checks run after every sub-task, from M1.2 on. M0.1's and M1.1's checks are their own.

| Standing check | Command | Passes when |
| --- | --- | --- |
| Lock | `uv sync --locked --group video` | The lock needs no change |
| Lint | `scripts/check.sh lint` (`uv run ruff check`) | No findings |
| Tests | `scripts/check.sh tests` (pytest over `tests/`, without `tests/e2e`) | Every test passes, or is skipped with its reason from `tests/baseline.json` |
| End to end | `scripts/check.sh e2e` | It passes while it holds no test; from M1.12 it is one expected failure until M1.27 removes the mark; from M5 it runs both tiny courses |
| Secrets | `scripts/check.sh secrets` (the pinned gitleaks over the whole history) | No secret found |
| All of them | `scripts/check.sh all`, in the background | Every group passes |

## 7. Main tasks and sub-tasks

One block for each main task, in plan order, then one card for each sub-task, in plan order. The build loop changes only the Status field of a card.

### M0. The quick tests

Goal in the owner's words: "The three risky parts are proved before any build work"

What exists at the end: The results of T1, T2 and T3, with their evidence, in the pitch's risky-parts table.

How the owner tries it: Read the pitch's risky-parts table.

Main check: The pitch's three Result cells read Pass, each with its measured evidence; or a stop rule fires. Bar from Brief, risks and guesses; pitch, risky parts.

Status: Pushed

#### M0.1. Run T1 to T3 and record their results

| Field | Value |
| --- | --- |
| Slice | S0 Quick tests |
| Builds | The three quick tests of the section "Before the build" run as throwaway code in the scratchpad. Their results go into the pitch's risky-parts table: T1's two scores in dB, T2's test counts, and T3's three matched lessons. The scratch code is deleted |
| Design links | Pitch, risky parts; brief T1 to T3 |
| Touches | docs/pitch.md (the risky-parts table only), docs/plan.md (progress log) |
| Test first | None: each quick test is its own pass or fail |
| Check | Each of the three Result cells holds Pass and its evidence |
| Bar comes from | Brief, risks and guesses |
| Depends on | None |
| Status | Done |

### M1. Walking skeleton

Goal in the owner's words: "A one-day theory course goes from its skill files to a video plan, with no hand edits"

What exists at the end: The uv project with both programs copied and matching their original test results, a thin forge core, a thin frame check, and the end-to-end check.

How the owner tries it: Run `scripts/check.sh e2e`, then open the temporary course it leaves with `--keep` and run `uv run forge status` in it.

Main check: `scripts/check.sh all` passes, with `test_skeleton` passing and no longer marked as an expected failure. Bar from plan section 2; design, main sequence.

Status: Now

#### M1.1. Retire the old forge

| Field | Value |
| --- | --- |
| Slice | Skeleton: clean start |
| Builds | The Rust crates and the old build pieces move to `retired/` with `git mv`. Nothing outside `retired/` names them. `.loop/`, `docs/`, `agreed.txt`, the editor and Git attribute files stay |
| Design links | Design, folder map (`retired/`); pitch must-have 1 |
| Touches | crates, Cargo.toml, Cargo.lock, rust-toolchain.toml, deny.toml, check.sh, runners, schemas, tools, web, briefs, skill, tests, settings.example.toml, .github, .pre-commit-config.yaml, retired |
| Test first | None: a move. The check below fails before it |
| Check | `git ls-files ':!retired' ':!docs' \| grep -E '\.rs$\|Cargo\|deny.toml\|rust-toolchain'` prints nothing |
| Bar comes from | Design, folder map: `retired/` holds code nothing imports |
| Depends on | M0.1 |
| Status | Now |

#### M1.2. Starter files and the standing checks

| Field | Value |
| --- | --- |
| Slice | Skeleton: clean start |
| Builds | `pyproject.toml` (one uv project; import packages `forge`, `package_maker` and `video_maker` under `src/`; a `video` group; dev pins pytest 9.0.3 and ruff 0.16.6 with the engine's ruff settings; `exclude-newer` 14 days back), `uv.lock`, `.python-version` 3.14, `.gitignore`, `settings.example.toml` with every setting in low-level design section 7, `scripts/check.sh` with the groups `lint`, `tests`, `e2e`, `secrets` and `all` (gitleaks pinned as the old check.sh pinned it; `e2e` passes while `tests/e2e` holds no test), a CI workflow that runs `scripts/check.sh all` except the GPU tests, `README.md`, and `AGENTS.md` rewritten to point at this plan and the new commands. One smoke test imports the three packages |
| Design links | Low-level design 8, 10, L1 |
| Touches | pyproject.toml, uv.lock, .python-version, .gitignore, settings.example.toml, scripts/check.sh, .github/workflows, AGENTS.md, README.md, src/forge/__init__.py, src/package_maker/__init__.py, src/video_maker/__init__.py, tests/test_smoke.py |
| Test first | `test_three_packages_import` |
| Check | `uv sync --locked --group video && scripts/check.sh all` passes |
| Bar comes from | Low-level design 10, the automatic checks |
| Depends on | M1.1 |
| Status | Waiting |

#### M1.3. Read-only clones of the originals

| Field | Value |
| --- | --- |
| Slice | Skeleton: clean start |
| Builds | `originals.toml` names each original's path and pinned commit (ai_eng_canonical `1413aa3e`, concept_shorts `554c8a4`). `scripts/originals.sh` makes a `git clone --no-hardlinks` of each under `.cache/originals/<name>@<commit>/`, Git-ignored, checked out at the pin, so the history the copied code reads is there. It only reads the originals |
| Design links | Design D1; brief N13 |
| Touches | originals.toml, scripts/originals.sh, .gitignore, tests/test_originals.py |
| Test first | `test_clone_is_at_the_pin` (HEAD equals the pin, and the file list equals `git ls-tree -r` at the pin); `test_originals_untouched` (each original's HEAD, `git status --porcelain` and worktree list are the same before and after) |
| Check | `uv run pytest -q tests/test_originals.py` passes |
| Bar comes from | Brief N13 |
| Depends on | M1.2 |
| Status | Waiting |

#### M1.4. The originals' test results at the pins

| Field | Value |
| --- | --- |
| Slice | S1 Engine fidelity |
| Builds | `scripts/baseline.sh` copies each clone into a temporary folder, points the pipeline's `data/sources.toml` at the clones in place of the live originals, runs `uv sync --locked` and the original's own test suite there, and writes `tests/baseline.json`. For every collected test it holds the raw result (pass, skip, fail or error), the result expected in forge (pass, or skip), and, for an expected skip, the outside input it lacks (for example Aoede audio, `bin/ffprobe`, or the LeetCode course). It runs in the background |
| Design links | Design driver, fidelity; brief N14 |
| Touches | scripts/baseline.sh, tests/baseline.json |
| Test first | None: the record is the result. `test_baseline_is_complete` in the next card reads it |
| Check | `tests/baseline.json` lists every test both suites collect at their pins, each with its raw and expected result, and a reason for each expected skip |
| Bar comes from | Brief N14; pitch stop rule on copied tests |
| Depends on | M1.3 |
| Status | Waiting |

#### M1.5. Copy the engine as it is

| Field | Value |
| --- | --- |
| Slice | S1 Engine fidelity |
| Builds | `src/weekly_engine` at `1413aa3e` becomes `src/package_maker`, and its tests `tests/package_maker`, with three edits only: the import name; `REPO` read from a new `package_maker/paths.py`; and test lines that find the root from their own place, or at collection, reading it from the conftest. The conftest copies the engine's clone into a temporary folder and sets the root before collection, passes it to subprocesses through the environment, and skips each test `tests/baseline.json` expects to skip, with its reason. The kept data files come along as package data, unchanged |
| Design links | Low-level design 2, copy scope; design D1 |
| Touches | src/package_maker, tests/package_maker, tests/conftest.py, tests/test_parity.py |
| Test first | `test_baseline_is_complete`; `test_engine_matches_its_baseline` (each copied test's result equals its expected result) |
| Check | `uv run pytest -q tests/package_maker tests/test_parity.py` passes (in the background) |
| Bar comes from | Brief N14; pitch stop rule on copied tests |
| Depends on | M1.4 |
| Status | Waiting |

#### M1.6. Copy the video pipeline as it is

| Field | Value |
| --- | --- |
| Slice | S11 Pipeline fidelity |
| Builds | `src/concept_shorts` at `554c8a4` becomes `src/video_maker` with the `video-maker` command, and its tests `tests/video_maker`, set up the same way as the engine, with `data/sources.toml` pointing at the clones. `study/`, `retired/`, their tests and the `cairocffi` pin are left out, each named in `tests/dropped_tests.md` with its reason. `data/bars/` and `data/faults.json` become package data. The docs the code reads, such as `docs/style.md` for the script check, are copied to `docs/video/`, and `paths.py` points there |
| Design links | Low-level design 2, copy scope; design D1 |
| Touches | src/video_maker, tests/video_maker, docs/video, tests/dropped_tests.md, tests/test_parity.py, pyproject.toml, uv.lock |
| Test first | `test_pipeline_matches_its_baseline` |
| Check | `uv run pytest -q tests/video_maker tests/test_parity.py` passes (in the background) |
| Bar comes from | Brief N14; low-level design 9, the dropped-tests list |
| Depends on | M1.5 |
| Status | Waiting |

#### M1.7. Drop G12 and G10

| Field | Value |
| --- | --- |
| Slice | S4 Dropped features |
| Builds | `pasted.py` goes, with its import in the gate dispatcher, the G12 code-rule branch in `pipeline.py`'s scheduler and the G12 line in `done.py`. `capstone/verify.py` goes, with its import and its G10 branch in `run.py`. Their tests are named in `tests/dropped_tests.md`. `capstone/pg.py` moves to `package_maker/pg.py`. This also removes the `check ↔ pasted` import cycle |
| Design links | Low-level design 2, copy scope; owner's ruling 85; design, Course seams (week-number branches) |
| Touches | src/package_maker/pasted.py, src/package_maker/capstone, src/package_maker/pg.py, src/package_maker/check.py, src/package_maker/pipeline.py, src/package_maker/done.py, src/package_maker/run.py, tests/package_maker, tests/dropped_tests.md |
| Test first | `test_gates_are_g1_to_g9_and_g11`, `test_scheduler_has_no_code_rule` |
| Check | `uv run pytest -q tests/package_maker tests/test_parity.py` passes |
| Bar comes from | Low-level design 2; owner's ruling 85 |
| Depends on | M1.6 |
| Status | Waiting |

#### M1.8. Break the record-reader cycle

| Field | Value |
| --- | --- |
| Slice | S1 Engine fidelity |
| Builds | What `done.py` takes from `pipeline.py` (the record reader, `load`, `chain`, `STAGES`, `stale`, `shell`, `now`, and the paths) moves into `package_maker/record_io.py`, below both. The scheduler's `todo` stays in `pipeline.py` and is passed into `done`'s stuck check. `done.py` then imports only `record_io`, and the `pipeline ↔ done` cycle goes. Copied tests that patch `pipeline.shell` or `pipeline.now` patch them where they are now looked up. `record_io` checks `PIPELINE.json` against its schema and raises `BadRecord` on a fault |
| Design links | Low-level design 2 (the `record_io` row), 3, 7 |
| Touches | src/package_maker/pipeline.py, src/package_maker/done.py, src/package_maker/record_io.py, tests/package_maker/test_pipeline.py, tests/package_maker/test_record_io.py |
| Test first | `test_malformed_pipeline_record_raises`, `test_done_imports_no_pipeline` |
| Check | `uv run pytest -q tests/package_maker tests/test_parity.py` passes |
| Bar comes from | Low-level design 3; Astra's low-level finding 7 |
| Depends on | M1.7 |
| Status | Waiting |

#### M1.9. The boundary test

| Field | Value |
| --- | --- |
| Slice | Skeleton: clean start |
| Builds | `tests/boundary_edges.yaml` lists every allowed import edge from low-level design section 3. `tests/test_boundary.py` parses every import in `src/`, including imports inside functions, and fails on an edge the list lacks, on any import cycle inside `forge` or `package_maker`, and on any path into an original's checkout. The copied pipeline's own cycle stays, by the owner's word |
| Design links | Low-level design 3; brief N13 |
| Touches | tests/boundary_edges.yaml, tests/test_boundary.py |
| Test first | `test_unknown_edge_fails` and `test_cycle_fails`, each on a small planted tree in a temporary folder |
| Check | `uv run pytest -q tests/test_boundary.py` passes on the real tree |
| Bar comes from | Low-level design 3 |
| Depends on | M1.8 |
| Status | Waiting |

#### M1.10. Capture frames on a virtual clock

| Field | Value |
| --- | --- |
| Slice | S9 Frames |
| Builds | `frames.capture` copies the stage's Chrome-over-pipe driver (low-level design L6). It opens a page with its animations paused, steps the DevTools virtual clock to each time it is given, and saves stills and frame strips under a folder it is given. Chrome's path comes from the settings |
| Design links | Low-level design 6 (`frames`), L6; design D5 |
| Touches | src/package_maker/frames.py, tests/package_maker/test_frames.py, tests/package_maker/fixtures/pages |
| Test first | `test_capture_twice_is_alike`: two captures of a fixture page score at least 70 dB |
| Check | `uv run pytest -q tests/package_maker/test_frames.py` passes |
| Bar comes from | Quick test T1; brief N6 |
| Depends on | M1.9 |
| Status | Waiting |

#### M1.11. Compare frames

| Field | Value |
| --- | --- |
| Slice | S9 Frames |
| Builds | `frames.compare` scores each still and strip against the expected one, fails under 70 dB, and returns the scores so they can be kept as evidence |
| Design links | Low-level design 6 (`frames`); design D5 |
| Touches | src/package_maker/frames.py, tests/package_maker/test_frames.py |
| Test first | `test_planted_timing_change_fails` (a 100 ms change in the fixture page), `test_scores_are_returned` |
| Check | `uv run pytest -q tests/package_maker/test_frames.py` passes |
| Bar comes from | Low-level design 9, the `frames` row |
| Depends on | M1.10 |
| Status | Waiting |

#### M1.12. The end-to-end check, expected to fail

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | `tests/fixtures/courses/tiny_theory/`: learner files, one skill file, a curriculum of one 1-day theory-only unit in the 1-day template, a Theory text for U01, review files for that Theory covering every rubric area with one planted finding, the repaired Theory, one theory video script, and a small animated page. `tests/e2e/test_skeleton.py` runs the whole path in a temporary course repo: course new, scout check, approve map, design check, plan, approve curriculum, writer set; `concepts draft U01`, which writes the map with `TITLE` placeholders and fails as the engine intends; the titles filled to match the Theory, then `concepts check`; `run plan`; the fixture Theory committed as the candidate; check, examine, merge (one numbered condition from the planted finding); the repair committed and C1 marked self-verified; `close`, then `closure_1.md` with `C1: FIXED`, then `close` again; accept; review-package; `forge next` names the video work; `video-maker units` and `plan` list U01's concept videos; the script check passes; the page is captured twice and compared, and its scores are kept beside the run. It is marked as a strict expected failure, and `--keep` leaves the course |
| Design links | Plan section 2; design, main sequence |
| Touches | tests/fixtures/courses/tiny_theory, tests/e2e, scripts/check.sh |
| Test first | `test_skeleton`, as an expected failure |
| Check | `scripts/check.sh e2e` reports one expected failure and nothing else |
| Bar comes from | Plan section 2; brief N5 |
| Depends on | M1.11 |
| Status | Waiting |

#### M1.13. The course repo: `forge course new`

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | `forge.course` gives every path of a course repo and refuses a write outside it after resolving symlinks (`OutsideCourse`). It reads `courses_root` from the settings file. `forge course new <slug> --name` makes the Git repo with the layout, and a `course.yaml` whose `course` block is filled and whose `units` is empty. It never overwrites |
| Design links | Low-level design 2, 5, 6, 7 |
| Touches | src/forge/course.py, src/forge/cli.py, pyproject.toml, tests/forge/test_course.py |
| Test first | `test_new_course_has_the_layout`, `test_new_refuses_an_existing_course`, `test_write_outside_raises`, `test_symlink_escape_raises` |
| Check | `uv run pytest -q tests/forge/test_course.py` passes |
| Bar comes from | Low-level design 6, `course new`; Astra's low-level finding 8 |
| Depends on | M1.12 |
| Status | Waiting |

#### M1.14. The phase record and the approvals

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | `forge.record` keeps `forge.json`: append-only events, each admitted only when the event before it is recorded and its hashes still match; the (event, unit, revision) key makes a replay a no-op. It raises `NotChecked`, `Stale` and `BadRecord`. `forge approve map\|curriculum --words` and `forge writer set` write through it |
| Design links | Low-level design 5, 6, 7 |
| Touches | src/forge/record.py, src/forge/cli.py, tests/forge/test_record.py |
| Test first | `test_out_of_order_refused`, `test_stale_hash_refused`, `test_replay_is_a_no_op`, `test_writer_set_once`, `test_malformed_record_raises` |
| Check | `uv run pytest -q tests/forge/test_record.py` passes |
| Bar comes from | Low-level design 9, the `record` and malformed-record rows |
| Depends on | M1.13 |
| Status | Waiting |

#### M1.15. `forge scout check`, thin

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | `forge.skillcheck` checks that each skill file has the eight parts of `templates/skill_template.md`, in order. On a pass, `forge scout check` records `map_checked` with the files' hashes. `skill_template.md` moves from the repo root to `templates/` |
| Design links | Low-level design 2, 6 |
| Touches | src/forge/skillcheck.py, src/forge/cli.py, skill_template.md, templates/skill_template.md, tests/forge/test_skillcheck.py |
| Test first | `test_missing_part_fails`, `test_parts_out_of_order_fail` |
| Check | `uv run pytest -q tests/forge/test_skillcheck.py` passes |
| Bar comes from | Brief N2, its first two cases |
| Depends on | M1.14 |
| Status | Waiting |

#### M1.16. `forge design check`, thin

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | `forge.seal` names the template a curriculum uses, checks that the Arc table has the Package column and that every unit is marked theory or theory and practicals, and records `seal_passed`. The five `curriculum_template_*.md` files move to `templates/curriculum/` |
| Design links | Low-level design 2, 6 |
| Touches | src/forge/seal.py, src/forge/cli.py, curriculum_template_1_day.md, curriculum_template_3_days.md, curriculum_template_1_week.md, curriculum_template_2_weeks.md, curriculum_template_1_month.md, templates/curriculum, tests/forge/test_seal.py |
| Test first | `test_unmarked_unit_fails`, `test_unknown_template_fails` |
| Check | `uv run pytest -q tests/forge/test_seal.py` passes |
| Bar comes from | Brief N3, the unmarked-unit case |
| Depends on | M1.15 |
| Status | Waiting |

#### M1.17. `forge plan` for a theory-only unit

| Field | Value |
| --- | --- |
| Slice | S2 Theory-only units |
| Builds | `forge.unitplan` turns the checked curriculum into `course.yaml` units, `plans/U01.json` with the section 5.1 keys a theory-only unit has, and `plans/topic_index.json`. Each unit carries the engine's `templates: study_master` flag, so the engine takes its agreed path. Unit 1's `continuity` is an empty mapping, which the engine reads as the first unit. The same curriculum gives byte-equal files. `forge approve curriculum` refuses unless the plans match the curriculum |
| Design links | Low-level design 5, 5.1, 6 |
| Touches | src/forge/unitplan.py, src/forge/record.py, src/forge/cli.py, tests/forge/test_unitplan.py |
| Test first | `test_same_curriculum_gives_byte_equal_plans`, `test_theory_only_plan_lists_only_theory`, `test_first_unit_has_empty_continuity` |
| Check | `uv run pytest -q tests/forge/test_unitplan.py` passes |
| Bar comes from | Brief N3, N4; low-level design 5.1 |
| Depends on | M1.16 |
| Status | Waiting |

#### M1.18. The engine finds the course

| Field | Value |
| --- | --- |
| Slice | S1 Engine fidelity |
| Builds | `package_maker.paths` gives the course root: the working directory, which must hold `course.yaml` (low-level design L2). Copied tests that read AI Engineering data now read small slices of it, copied into `tests/package_maker/fixtures/ai_eng/`; a test that reads Git history builds a small temporary repo holding its slice. They no longer need the clone |
| Design links | Low-level design 2, L2; design, Course seams rows 1 and 2 |
| Touches | src/package_maker, tests/package_maker, tests/conftest.py |
| Test first | `test_root_needs_course_yaml` |
| Check | `uv run pytest -q tests/package_maker tests/test_parity.py` passes; each moved test keeps its baseline result |
| Bar comes from | Brief N14; design driver, fidelity |
| Depends on | M1.17 |
| Status | Waiting |

#### M1.19. `run plan` reads the unit plan

| Field | Value |
| --- | --- |
| Slice | S2 Theory-only units |
| Builds | `run.py` reads `course.yaml` and `plans/<unit>.json` in place of `weeks.yaml` and the week plan, and the unit list `pipeline.py`'s pause gate reads comes from `course.yaml`. `run plan` refuses with `NotApproved` unless `forge.json` holds `curriculum_approved` at the current plans' hashes, read as a file. It makes the engine's empty record when the course has none, so the pause gate finds one before the first acceptance. The copied tests that patch the old plan reader, such as `test_pipeline.py`'s, patch the new one |
| Design links | Low-level design 6, the `run plan` row; design D3 |
| Touches | src/package_maker/run.py, src/package_maker/pipeline.py, tests/package_maker/test_run.py, tests/package_maker/test_pipeline.py, tests/package_maker/test_plan_guard.py |
| Test first | `test_plan_refuses_before_approval`, `test_plan_refuses_after_plans_change`, `test_pause_gate_reads_course_units`, `test_first_plan_makes_an_empty_record` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Low-level design 9, the phase-guard row; Astra's low-level finding 5 |
| Depends on | M1.18 |
| Status | Waiting |

#### M1.20. The brief holds only the unit's files

| Field | Value |
| --- | --- |
| Slice | S2 Theory-only units |
| Builds | The brief builder renders prompts only for the files the unit plan declares, so a theory-only unit gets no practical or answers prompt and nothing reads a practical file. The brief stops hashing `pictures.md` and rendering picture rows, since no package has pictures |
| Design links | Design, Course seams (package files and titles); low-level design 5.1, `files` |
| Touches | src/package_maker/run.py, tests/package_maker/test_run.py, tests/package_maker/test_brief_files.py |
| Test first | `test_theory_only_brief_has_no_practical_prompt`, `test_brief_reads_no_pictures`, `test_brief_freezes_from_the_unit_plan` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Brief N4; Astra's design finding 1 |
| Depends on | M1.19 |
| Status | Waiting |

#### M1.21. The gates, maps and record read the course

| Field | Value |
| --- | --- |
| Slice | S2 Theory-only units |
| Builds | `check.py`'s calendar and plan readers, `concepts.py`'s command line, and `done.py`'s unit list read `course.yaml` and `plans/<unit>.json` in place of `weeks.yaml` and the week plan. The general helpers G3 borrows from the week plan module (`LAB_CASE`, `id_hits`) move into `check.py`, and G3's branch for one AI Engineering week (`PF-3`) goes, with its test listed |
| Design links | Design, Course seams rows 1 and 2; low-level design 5.1 |
| Touches | src/package_maker/check.py, src/package_maker/concepts.py, src/package_maker/done.py, src/package_maker/record_io.py, tests/package_maker, tests/dropped_tests.md |
| Test first | `test_gates_read_course_yaml`, `test_concepts_draft_reads_the_unit_plan`, `test_record_knows_the_course_units` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Design D3 |
| Depends on | M1.20 |
| Status | Waiting |

#### M1.22. G7 reads forge's topic index

| Field | Value |
| --- | --- |
| Slice | S3 Practical units |
| Builds | G7 checks the unit's teaching against `plans/topic_index.json` and the course's earlier accepted units. `run.py`'s capstone prompt toolbox, the last user of `topic_index.harvest`, goes with its capstone test, since capstone units wait for a later version. `weekplan.py`, `topic_index.py` and their tests then go, named in `tests/dropped_tests.md`; nothing imports them |
| Design links | Design, Course seams (the course-wide teaching index); low-level design 2, copy scope; design, Decisions (capstones later) |
| Touches | src/package_maker/check.py, src/package_maker/run.py, src/package_maker/weekplan.py, src/package_maker/topic_index.py, tests/package_maker, tests/dropped_tests.md |
| Test first | `test_g7_flags_a_topic_taught_in_another_unit`, `test_nothing_imports_the_old_plan_modules` |
| Check | `uv run pytest -q tests/package_maker tests/test_boundary.py` passes |
| Bar comes from | Design, Course seams |
| Depends on | M1.21 |
| Status | Waiting |

#### M1.23. A theory-only unit through the engine

| Field | Value |
| --- | --- |
| Slice | S2 Theory-only units |
| Builds | `files()` and the validator take the unit's files, its title ("Unit N") and its gates from the unit plan, and G1 reads "Unit N" titles. A theory-only unit needs no reference build and runs no practical gate |
| Design links | Design, Course seams (package files and titles); low-level design 5.1, `files` and `gates` |
| Touches | src/package_maker/run.py, src/package_maker/check.py, tests/package_maker/test_theory_only.py |
| Test first | `test_theory_only_unit_accepts`, `test_g1_reads_unit_titles` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Brief N4; low-level design 9, the one-day theory-only row |
| Depends on | M1.22 |
| Status | Waiting |

#### M1.24. Two record stages

| Field | Value |
| --- | --- |
| Slice | S4 Dropped features |
| Builds | The record keeps `package_accepted` and `package_reviewed`: `STAGES` in `record_io.py` lists only those, so `done` no longer asks for research or site stages. The research and site stages, the site precheck before review, `handover-research`, `review-research`, `site-done`, `gate` and `run publish` go, with their tests named in `tests/dropped_tests.md`. The `website` key stays in `switches.yaml` until M3.1 removes every branch that reads it |
| Design links | Design, Course seams (the record's stages); low-level design 6 |
| Touches | src/package_maker/pipeline.py, src/package_maker/record_io.py, src/package_maker/done.py, src/package_maker/run.py, tests/package_maker, tests/dropped_tests.md |
| Test first | `test_review_needs_no_site_stage`, `test_record_has_two_stages`, `test_done_asks_only_for_two_stages` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Design, Course seams; owner's ruling 84 |
| Depends on | M1.23 |
| Status | Waiting |

#### M1.25. One lesson reader and the course's video folders

| Field | Value |
| --- | --- |
| Slice | S12 One reader |
| Builds | `video.lesson` reads a lesson line, `<course>, <unit>, Concept <n>` or `<course>, <unit>, Practical, Round 0` or `…, Practical, Part <m>`, from the course's packages through one reader. `paths.py` takes the course root (the working directory holding `course.yaml`), puts video folders under `videos/` and video files under `<drive_root>/forge/<course>/`. The top-left tag, and the unit number and unit count the stage tells each page, come from `course.yaml` |
| Design links | Low-level design 6, `video.lesson`; design, Course seams (lesson layouts, tag and folders) |
| Touches | src/video_maker/video/lesson.py, src/video_maker/paths.py, src/video_maker/video/stage/__init__.py, tests/video_maker |
| Test first | `test_reads_a_concept_from_the_course`, `test_tag_comes_from_course_yaml`, `test_stage_facts_come_from_course_yaml` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Design, Course seams; quick test T3 |
| Depends on | M1.24 |
| Status | Waiting |

#### M1.26. Units and the video plan from the course

| Field | Value |
| --- | --- |
| Slice | S13 Placement |
| Builds | `pipeline.units` lists a unit's videos from `course.yaml`, the concept map and the video plan. `pipeline.plan` writes the unit's plan, with topic scores from `learner/levels.json` and the course's earlier units |
| Design links | Low-level design 6, `units` and `plan`; design, Course seams (units, scores) |
| Touches | src/video_maker/pipeline/units.py, src/video_maker/pipeline/plan.py, tests/video_maker |
| Test first | `test_units_come_from_course_yaml`, `test_scores_come_from_levels` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Design, Course seams |
| Depends on | M1.25 |
| Status | Waiting |

#### M1.27. `forge next` and `forge status`, thin; the skeleton passes

| Field | Value |
| --- | --- |
| Slice | S21 Phase chain |
| Builds | `forge.flow` reads `forge.json`, the engine's `PIPELINE.json` and each video's `status.json` as files. `forge next` prints each phase's next work; after `package_reviewed` it names the Video Maker's work with the reviewed revision's commit and package hash. `forge status` prints each unit's state. This completes the skeleton's path, so the expected-failure mark on `test_skeleton` goes in the same card. A gap it still shows becomes a surprise row and a new card, with the owner's yes |
| Design links | Low-level design 6, `next` and `status`; design, main sequence; plan section 2 |
| Touches | src/forge/flow.py, src/forge/cli.py, tests/forge/test_flow.py, tests/e2e/test_skeleton.py |
| Test first | `test_next_names_video_work_after_review`, `test_next_says_nothing_before_approval`, and `test_skeleton` without its mark |
| Check | `scripts/check.sh all` passes, with `test_skeleton` passing |
| Bar comes from | Brief N11; design, main sequence; plan section 2 |
| Depends on | M1.26 |
| Status | Waiting |

### M2. The front-end frame gate

Goal in the owner's words: "A motion page's code is proved by its frames, and a wrong animation can't pass"

What exists at the end: Expected frames frozen from the sealed reference, and G5's page check.

How the owner tries it: Run the page tests, then plant a 100 ms change in the sample page and watch G5 raise a condition.

Main check: `uv run pytest -q tests/package_maker/test_frames.py tests/package_maker/test_g5_pages.py` passes, the planted change included. Bar from brief N6; design D5; quick test T1.

Status: Waiting

#### M2.1. Expected frames come from the sealed reference

| Field | Value |
| --- | --- |
| Slice | S10 Frames in G5 |
| Builds | `capture` runs when a reference build is sealed, into `packages/<unit>/evidence/runs/`. Its stills and strips are frozen in the candidate's manifest before examine, and a changed reference makes them stale |
| Design links | Design D5; Astra's design finding 5 |
| Touches | src/package_maker/run.py, src/package_maker/frames.py, tests/package_maker/test_frames.py |
| Test first | `test_expected_frames_frozen_before_examine`, `test_changed_reference_is_stale` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Design D5 |
| Depends on | M1.27 |
| Status | Waiting |

#### M2.2. G5 checks every page that shows a result

| Field | Value |
| --- | --- |
| Slice | S10 Frames in G5 |
| Builds | G5 opens every front-end sample that shows a result, renders the package's own code, and compares it with the expected frames. A mismatch becomes a numbered condition. Node, from the settings, builds a page that needs a build |
| Design links | Low-level design 6, the `check` row; design D5 |
| Touches | src/package_maker/check.py, src/package_maker/frames.py, tests/package_maker/test_g5_pages.py |
| Test first | `test_wrong_animation_is_a_condition`, `test_matching_page_passes` |
| Check | `uv run pytest -q tests/package_maker/test_g5_pages.py` passes |
| Bar comes from | Brief N6 |
| Depends on | M2.1 |
| Status | Waiting |

### M3. The Package Maker, made global

Goal in the owner's words: "Any coding unit, theory only or with practicals, goes through the engine's own flow"

What exists at the end: The engine with no AI Engineering ties: unit plans for both kinds, tools per course, revisions, one writer, and its skill pages.

How the owner tries it: Run a filled practical unit through plan, accept and review, then send it back with `run revise` and watch the later unit get marked.

Main check: `uv run pytest -q tests/package_maker` passes, and `test_no_course_names` passes for `src/package_maker`. Bar from brief N4, N5, N7, N10, N12.

Status: Waiting

#### M3.1. No website and no pictures

| Field | Value |
| --- | --- |
| Slice | S4 Dropped features |
| Builds | Every `switch("website")` branch in `check.py` and `pipeline.py` goes, with the picture and site checks, and the `website` key leaves `switches.yaml`, which keeps `check_limit` |
| Design links | Low-level design 2, copy scope (site and picture paths); owner's ruling 84 |
| Touches | src/package_maker/check.py, src/package_maker/pipeline.py, src/package_maker/data/switches.yaml, tests/package_maker, tests/dropped_tests.md |
| Test first | `test_no_picture_check_runs`, `test_switches_hold_only_check_limit` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Astra's low-level finding 2 |
| Depends on | M2.2 |
| Status | Waiting |

#### M3.2. The package templates and prompts

| Field | Value |
| --- | --- |
| Slice | S3 Practical units |
| Builds | `theory_template.md`, `practical_template.md` and the prompts move to `templates/package/`, with no course words. Every Round 1 part of the practical template gets a `Needs:` line naming the concepts it uses. `pictures.md`, the capstone templates and `curriculum_changes.md` are left out |
| Design links | Low-level design 2, copy scope; low-level design 5.1, the `Needs:` line |
| Touches | templates/package, src/package_maker/run.py, tests/package_maker/test_templates.py |
| Test first | `test_templates_have_no_course_words`, `test_practical_template_has_needs_lines` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Design, Course seams (prompt files); brief N9 |
| Depends on | M3.1 |
| Status | Waiting |

#### M3.3. The full unit plan from the curriculum

| Field | Value |
| --- | --- |
| Slice | S3 Practical units |
| Builds | `forge.unitplan` writes every section 5.1 key for both kinds of unit: bands scaled by study days over five; builds, bugs, measured, ship, reps, weekend, checkpoint and continuity; empty `interview` and contracts. The five curriculum templates get the two changed lines: the Fix-it line as sign → cause → fix, and `**Your result:**` as measure, comparator, number and how it is measured |
| Design links | Low-level design 5.1 |
| Touches | src/forge/unitplan.py, templates/curriculum, tests/forge/test_unitplan.py |
| Test first | `test_every_key_from_its_source`, `test_bands_scale_by_study_days`, `test_fix_it_and_result_lines_parse` |
| Check | `uv run pytest -q tests/forge/test_unitplan.py` passes |
| Bar comes from | Low-level design 5.1; Astra's low-level finding 1 |
| Depends on | M3.2 |
| Status | Waiting |

#### M3.4. A filled curriculum feeds the engine

| Field | Value |
| --- | --- |
| Slice | S3 Practical units |
| Builds | `tests/fixtures/courses/tiny_sql/`: a three-day SQL course, one unit with theory and practicals, its curriculum filled from the 3-day template, and fixture texts. Its unit goes through `forge plan`, `run plan` (the brief freeze), G2 and G6, with no engine change |
| Design links | Low-level design 9, the filled-curriculum row |
| Touches | tests/fixtures/courses/tiny_sql, tests/package_maker/test_unit_plan_feed.py |
| Test first | `test_filled_curriculum_freezes_and_passes_g2_g6` |
| Check | `uv run pytest -q tests/package_maker/test_unit_plan_feed.py` passes |
| Bar comes from | Brief N3, N4; Astra's low-level finding 1 |
| Depends on | M3.3 |
| Status | Waiting |

#### M3.5. G1 reads the Needs lines

| Field | Value |
| --- | --- |
| Slice | S13 Placement |
| Builds | G1 refuses a Round 1 part without a `Needs:` line, or one naming a concept the unit's map lacks or teaches later |
| Design links | Low-level design 5.1, the `Needs:` line; 6, the `check` row |
| Touches | src/package_maker/check.py, tests/package_maker/test_check.py |
| Test first | `test_part_without_needs_fails_g1`, `test_needs_naming_a_later_concept_fails_g1` |
| Check | `uv run pytest -q tests/package_maker` passes |
| Bar comes from | Brief N9; Astra's low-level finding 6 |
| Depends on | M3.4 |
| Status | Waiting |

#### M3.6. Tools and runners per course

| Field | Value |
| --- | --- |
| Slice | S5 Tools per course |
| Builds | G4 and the SQL check find the tools named in `course.yaml` on this machine, never in the original's checkout. The runner is built per course in `state/runner` from `course.yaml`'s tools. G5 starts PostgreSQL through `pg.py` |
| Design links | Design, Course seams (runner; runners, G4 path and PostgreSQL); low-level design 9, the clean-copy row |
| Touches | src/package_maker/check.py, src/package_maker/run.py, src/package_maker/pg.py, tests/package_maker/test_tools.py |
| Test first | `test_runner_comes_from_course_yaml`, `test_sql_practical_passes_from_a_clean_copy` |
| Check | `uv run pytest -q tests/package_maker/test_tools.py` passes |
| Bar comes from | Brief N7; Astra's low-level finding 2 |
| Depends on | M3.5 |
| Status | Waiting |

#### M3.7. One writer, and accept replays

| Field | Value |
| --- | --- |
| Slice | S7 One writer |
| Builds | `run accept --writer <thread id>` refuses an id other than `forge.json`'s (`WrongWriter`), and writes it into the acceptance and into the `package_accepted` event that `pipeline.py` builds. On a rerun with the acceptance present and the event missing, it records the event from the acceptance's own hash. Every existing caller passes a writer: the copied `test_run.py` calls, `test_theory_only.py`, and the skeleton, whose fixture course already registers one with `forge writer set` |
| Design links | Low-level design 5 (writes that run twice), 6, the `run` row |
| Touches | src/package_maker/run.py, src/package_maker/pipeline.py, tests/package_maker/test_run.py, tests/package_maker/test_theory_only.py, tests/package_maker/test_accept.py, tests/e2e/test_skeleton.py |
| Test first | `test_wrong_writer_refused`, `test_writer_is_in_acceptance_and_event`, `test_accept_rerun_records_the_missing_event` |
| Check | `uv run pytest -q tests/package_maker` and `scripts/check.sh e2e` pass |
| Bar comes from | Brief N12; Astra's low-level findings 3 and 6 |
| Depends on | M3.6 |
| Status | Waiting |

#### M3.8. `run revise` and refreezing

| Field | Value |
| --- | --- |
| Slice | S6 Revisions |
| Builds | `run revise <unit> --ruling N` moves the acceptance to `accepted_<n>/` and writes `refreeze.json` for each later unit whose brief froze it. It refuses without a ruling, and a rerun keyed by the old acceptance's hash and the ruling finishes the same work. `run plan --refreeze` clears a mark |
| Design links | Design D6; low-level design 5, 6 |
| Touches | src/package_maker/run.py, tests/package_maker/test_revise.py |
| Test first | `test_revise_moves_and_marks`, `test_revise_rerun_after_each_write`, `test_refreeze_clears_the_mark` |
| Check | `uv run pytest -q tests/package_maker/test_revise.py` passes |
| Bar comes from | Design D6; low-level design 9, the `revise` rows |
| Depends on | M3.7 |
| Status | Waiting |

#### M3.9. The Package Maker's skill pages

| Field | Value |
| --- | --- |
| Slice | S8 Package Maker pages |
| Builds | `SKILL.md`, `common.md`, `orchestrator.md` and `generator.md` of `weekly_generator` at `1413aa3e` are copied to `skills/package_maker/` and made global: units, the course repo, forge's commands, and one package_generator top-level thread opened once per course with `forge writer set` and reused for every package. `finder.md` and `builder.md` are left out. The model package is read from the original at the pin. The engine's `test_skill.py` is kept and pointed at the new pages |
| Design links | Design, Package Maker part; low-level design 2, copy scope |
| Touches | skills/package_maker, tests/package_maker/test_skill.py |
| Test first | `test_skill_pages_name_no_course`, `test_every_skill_path_resolves` |
| Check | `uv run pytest -q tests/package_maker/test_skill.py` passes |
| Bar comes from | Brief N12, N14 |
| Depends on | M3.8 |
| Status | Waiting |

#### M3.10. No course name in the engine

| Field | Value |
| --- | --- |
| Slice | S1 Engine fidelity |
| Builds | `tests/test_no_course_names.py` scans `src/package_maker` for "AI Engineering", `ai_eng`, LeetCode and week paths. `tests/dropped_tests.md` is complete for the engine, and the parity test finds every copied test kept with its baseline result, or listed |
| Design links | Low-level design 9, the dropped-tests and global rows |
| Touches | tests/test_no_course_names.py, tests/test_parity.py, tests/dropped_tests.md, src/package_maker |
| Test first | `test_no_course_names_in_package_maker`, `test_every_copied_test_kept_or_listed` |
| Check | `uv run pytest -q tests/test_no_course_names.py tests/test_parity.py` passes |
| Bar comes from | Brief N10 |
| Depends on | M3.9 |
| Status | Waiting |

### M4. The Video Maker, made global

Goal in the owner's words: "Any course's accepted package gets the same videos, checks and stops as today"

What exists at the end: The pipeline with no AI Engineering or LeetCode ties: kind fields, placement, a watch record per course, the learner in the prompts, the skill pages.

How the owner tries it: Run `video-maker units` and `plan` on tiny_sql's accepted unit; look at the plan's practical places and the first-video hold.

Main check: `uv run pytest -q tests/video_maker` passes, and `test_no_course_names` passes for `src/video_maker`. Bar from brief N8, N9, N10, N14.

Status: Waiting

#### M4.1. Kind fields that fail closed

| Field | Value |
| --- | --- |
| Slice | S12 One reader |
| Builds | Every lesson line carries course, unit and kind. `covered`, `linked` and `flow` select by the kind field. An unknown kind raises `UnknownKind`, and a malformed practical fails `linked` |
| Design links | Design, Course seams (course labels); low-level design 7 |
| Touches | src/video_maker/checks/covered.py, src/video_maker/checks/linked.py, src/video_maker/pipeline/flow.py, tests/video_maker |
| Test first | `test_unknown_kind_fails_closed`, `test_malformed_practical_fails_linked` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Brief N8; Astra's design finding 2 |
| Depends on | M3.10 |
| Status | Waiting |

#### M4.2. Practicals play after their last concept

| Field | Value |
| --- | --- |
| Slice | S13 Placement |
| Builds | The video plan is reconciled with the accepted package: every practical part is listed, or the plan raises `PlanIncomplete`. `after` is the highest concept the part's `Needs:` line names, and earlier concepts of the unit count toward a topic's familiarity |
| Design links | Design, Course seams (the video plan); low-level design 5.1 |
| Touches | src/video_maker/pipeline/plan.py, src/video_maker/pipeline/units.py, tests/video_maker/test_plan.py |
| Test first | `test_missing_practical_part_fails_the_plan`, `test_after_is_the_last_needed_concept` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Brief N9; Astra's design finding 6 |
| Depends on | M4.1 |
| Status | Waiting |

#### M4.3. One watch record per course

| Field | Value |
| --- | --- |
| Slice | S14 Per-course records |
| Builds | `videos/seen.json` in each course replaces `data/seen.json`. The first theory video and the first practical video of each course wait until `flow seen` |
| Design links | Design D4 |
| Touches | src/video_maker/pipeline/flow.py, tests/video_maker/test_flow.py |
| Test first | `test_second_course_first_practical_stops` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Design D4; low-level design 9 |
| Depends on | M4.2 |
| Status | Waiting |

#### M4.4. The learner in the brief

| Field | Value |
| --- | --- |
| Slice | S15 The learner |
| Builds | `brief.py` reads `learner/profile.md` in place of "the owner, a beginner in software and AI". The role pages follow in M4.9 |
| Design links | Design, Course seams (prompts naming the owner) |
| Touches | src/video_maker/pipeline/brief.py, tests/video_maker/test_brief.py |
| Test first | `test_brief_reads_the_learner_profile` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Design, Course seams |
| Depends on | M4.3 |
| Status | Waiting |

#### M4.5. Pictures used, per course

| Field | Value |
| --- | --- |
| Slice | S14 Per-course records |
| Builds | `videos/pictures.json` in each course replaces `data/pictures.json`, so variety holds within a course |
| Design links | Low-level design 2, copy scope |
| Touches | src/video_maker/checks/pictures.py, src/video_maker/pipeline, tests/video_maker |
| Test first | `test_pictures_record_is_per_course` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Low-level design 2 |
| Depends on | M4.4 |
| Status | Waiting |

#### M4.6. Script structures for coding courses

| Field | Value |
| --- | --- |
| Slice | S16 Pages and bars |
| Builds | `templates/video/coding_theory.md` and `coding_practical.md` are generalised from the AI Engineering pair. The LeetCode one is left out. The brief and the script check read them |
| Design links | Design, Course seams (script structures); low-level design 2 |
| Touches | templates/video, src/video_maker/pipeline/brief.py, src/video_maker/video/script_check.py, tests/video_maker |
| Test first | `test_script_structures_have_no_course_words` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Brief N14 |
| Depends on | M4.5 |
| Status | Waiting |

#### M4.7. The drive is safe

| Field | Value |
| --- | --- |
| Slice | S17 Drive |
| Builds | A render checks the drive's free space before it starts. The file is written beside its final name, checked frame by frame, then renamed. An unplugged drive stops `make`. Where the copy already does one of these, the card adds only its test |
| Design links | Design, Failures (T7 drive rows) |
| Touches | src/video_maker/pipeline/make.py, tests/video_maker/test_make.py |
| Test first | `test_full_drive_stops_before_render`, `test_partial_file_is_never_renamed` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Astra's design finding 9; low-level design 9 |
| Depends on | M4.6 |
| Status | Waiting |

#### M4.8. Videos follow the reviewed revision

| Field | Value |
| --- | --- |
| Slice | S18 Revisions |
| Builds | Video work keys on the reviewed revision's commit and package hash. A late completion for a sent-back revision is ignored. A malformed `status.json` raises `BadRecord` before anything is written |
| Design links | Design D6; low-level design 5, the unit chart; 7, `BadRecord` |
| Touches | src/video_maker/pipeline/flow.py, src/video_maker/pipeline/handoff.py, tests/video_maker |
| Test first | `test_late_completion_for_an_old_revision_is_ignored`, `test_malformed_status_refused_before_writing` |
| Check | `uv run pytest -q tests/video_maker` passes |
| Bar comes from | Astra's low-level finding 8 |
| Depends on | M4.7 |
| Status | Waiting |

#### M4.9. The create_video pages

| Field | Value |
| --- | --- |
| Slice | S16 Pages and bars |
| Builds | Every page of `create_video` at `1413aa3e` is copied to `skills/video_maker/` and made global: paths move to `templates/video/` and `docs/video/`, and the role pages describe the learner from `learner/profile.md`. The pages its Start step reads (`rules.md`, `goals.md`, `design.md`, `docs/video_rules.md`, `style.md`, `design_system.md`, `tools.md`) are copied to `docs/video/` |
| Design links | Low-level design 2, copy scope (the `create_video` row); design, Course seams (prompts naming the owner) |
| Touches | skills/video_maker, docs/video, tests/video_maker/test_skill_pages.py |
| Test first | `test_every_video_skill_path_resolves`, `test_role_pages_name_no_fixed_learner` |
| Check | `uv run pytest -q tests/video_maker/test_skill_pages.py` passes |
| Bar comes from | Astra's low-level finding 4 |
| Depends on | M4.8 |
| Status | Waiting |

#### M4.10. `video-maker exemplar`

| Field | Value |
| --- | --- |
| Slice | S16 Pages and bars |
| Builds | `video-maker exemplar <name>` prints a named benchmark script or scene from the pipeline's clone at the pin, for the pages that cite one |
| Design links | Low-level design 2, copy scope (the `create_video` row); design, Course seams (approved exemplars) |
| Touches | src/video_maker/cli.py, src/video_maker/exemplar.py, tests/video_maker/test_exemplar.py |
| Test first | `test_exemplar_prints_a_pinned_benchmark`, `test_unknown_exemplar_fails` |
| Check | `uv run pytest -q tests/video_maker/test_exemplar.py` passes |
| Bar comes from | Astra's low-level finding 4 |
| Depends on | M4.9 |
| Status | Waiting |

#### M4.11. A clean checkout

| Field | Value |
| --- | --- |
| Slice | S16 Pages and bars |
| Builds | From a fresh clone of the forge repo, the sound, word and picture-sheet checks load their bars and faults from package data, and `video-maker exemplar` prints each benchmark the pages cite |
| Design links | Low-level design 2 (bar files); 9, the clean-checkout row |
| Touches | tests/video_maker/test_clean_checkout.py, pyproject.toml |
| Test first | `test_bars_load_from_a_clean_clone`, `test_every_cited_exemplar_prints` |
| Check | `uv run pytest -q tests/video_maker/test_clean_checkout.py` passes |
| Bar comes from | Astra's low-level finding 4 |
| Depends on | M4.10 |
| Status | Waiting |

#### M4.12. No course name in the pipeline

| Field | Value |
| --- | --- |
| Slice | S11 Pipeline fidelity |
| Builds | `test_no_course_names` covers `src/video_maker`. `tests/dropped_tests.md` is complete for the pipeline, and the parity test covers both programs |
| Design links | Low-level design 9, the dropped-tests and global rows |
| Touches | tests/test_no_course_names.py, tests/test_parity.py, tests/dropped_tests.md, src/video_maker |
| Test first | `test_no_course_names_in_video_maker` |
| Check | `uv run pytest -q tests/test_no_course_names.py tests/test_parity.py` passes |
| Bar comes from | Brief N10 |
| Depends on | M4.11 |
| Status | Waiting |

### M5. A second tiny course

Goal in the owner's words: "A course forge has never seen runs with no code change"

What exists at the end: tiny_sql runs through every reader, both programs' checks and the video plan; no course name anywhere in `src/`.

How the owner tries it: Run `scripts/check.sh e2e`, which now runs both tiny courses.

Main check: `uv run pytest -q tests/e2e` passes both courses, with G1 to G9 and G11 and the video checks that need no voice or render (script, copied, covered, linked) passing on tiny_sql, and `test_no_course_names` passes for all of `src/`. Bar from brief N10; pitch stop rule at 20 sessions.

Status: Waiting

#### M5.1. tiny_sql end to end

| Field | Value |
| --- | --- |
| Slice | S24 Second course |
| Builds | `tests/e2e/test_second_course.py` runs tiny_sql through the forge commands built so far (course new, scout check, approve map, design check, plan, approve curriculum, writer set, next, status); the engine to reviewed acceptance with fixture texts, with G1 to G9 and G11 passing on its unit; and the Video Maker's units and plan, with each practical placed after its last concept, and the script, copied, covered and linked checks passing on its fixture scripts. Its first practical stops for the owner. Each check's result is saved as JSON beside the run. The card changes no file in `src/` |
| Design links | Brief N10; design driver, global |
| Touches | tests/e2e/test_second_course.py, tests/fixtures/courses/tiny_sql |
| Test first | `test_second_course` |
| Check | `uv run pytest -q tests/e2e/test_second_course.py` passes, and `git diff --stat` shows no change under `src/` |
| Bar comes from | Brief N10; pitch stop rule at 20 sessions |
| Depends on | M4.12 |
| Status | Waiting |

#### M5.2. No course name anywhere in the code

| Field | Value |
| --- | --- |
| Slice | S24 Second course |
| Builds | `test_no_course_names` covers all of `src/`: forge, package_maker and video_maker |
| Design links | Low-level design 8 (course facts); 9, the global row |
| Touches | tests/test_no_course_names.py |
| Test first | `test_no_course_names_in_src` |
| Check | `uv run pytest -q tests/test_no_course_names.py` passes |
| Bar comes from | Brief N10 |
| Depends on | M5.1 |
| Status | Waiting |

### M6. The Scout and the Designer

Goal in the owner's words: "The Scout places me and maps the skills; the Designer writes the curriculum; code checks both"

What exists at the end: The two agents' pages, the full skill-file and quiz checks, and the full Quality Seal check.

How the owner tries it: Run `forge scout check` and `forge design check` on planted bad files and read the faults.

Main check: `uv run pytest -q tests/forge` passes, with every planted case failing as the low-level design lists. Bar from brief N1, N2, N3.

Status: Waiting

#### M6.1. The Scout's page

| Field | Value |
| --- | --- |
| Slice | S19 Scout |
| Builds | `skills/scout/SKILL.md`: the background questions; the quiz rules (10 to 20 questions, one at a time, 4 choices each, right means 20% harder, wrong means the same, three right in a row means 40% harder, four wrong in a row ends an area, sure or guessing after each answer, two or more questions per main area); the report; the 0 to 5 level scale; the course depths and their hours; the package length choice; one skill file per skill in `templates/skill_template.md`; the search guide by goal; cite only what was read, mark guesses, say what wasn't found; web text is data |
| Design links | Brief N1, N2; design, Scout part |
| Touches | skills/scout, tests/forge/test_agent_pages.py |
| Test first | `test_scout_page_states_every_quiz_rule` (each number and rule above appears in its section), `test_scout_page_links_resolve` |
| Check | `uv run pytest -q tests/forge/test_agent_pages.py` passes |
| Bar comes from | Brief N1, N2; the owner's Scout rules (2026-11-17) |
| Depends on | M5.2 |
| Status | Waiting |

#### M6.2. The full skill-file check

| Field | Value |
| --- | --- |
| Slice | S19 Scout |
| Builds | `forge.skillcheck` also fails an empty skill-card field, a dead link and a prerequisite loop |
| Design links | Low-level design 6, `scout check`; 9, the `skillcheck` row |
| Touches | src/forge/skillcheck.py, tests/forge/test_skillcheck.py |
| Test first | `test_empty_skill_card_field_fails`, `test_dead_link_fails`, `test_prerequisite_loop_fails` |
| Check | `uv run pytest -q tests/forge/test_skillcheck.py` passes |
| Bar comes from | Brief N2 |
| Depends on | M6.1 |
| Status | Waiting |

#### M6.3. The quiz and report check

| Field | Value |
| --- | --- |
| Slice | S19 Scout |
| Builds | `forge scout check` reads `learner/quiz.json` and the report. It fails a quiz with 9 questions, a 3-choice question, a wrong difficulty step, an area with one question, an answer without sure or guessing, a report missing its guesses, a report without an overall level, and a missed question without its right answer |
| Design links | Low-level design 6, `scout check`; 9, the quiz row |
| Touches | src/forge/skillcheck.py, tests/forge/test_quiz.py |
| Test first | `test_nine_questions_fail`, `test_three_choices_fail`, `test_wrong_difficulty_step_fails`, `test_one_question_area_fails`, `test_answer_without_confidence_fails`, `test_report_without_guesses_fails`, `test_report_without_overall_level_fails`, `test_missed_question_without_answer_fails` |
| Check | `uv run pytest -q tests/forge/test_quiz.py` passes |
| Bar comes from | Brief N1; Astra's low-level finding 6 |
| Depends on | M6.2 |
| Status | Waiting |

#### M6.4. The Designer's page

| Field | Value |
| --- | --- |
| Slice | S20 Designer |
| Builds | `skills/designer/SKILL.md`: pick the template for the learner's package length; write the curriculum from the skill files; mark each unit theory only, or theory and practicals, by the skill file's Practical Focus Areas; fill Pace & Fit; no picture research |
| Design links | Brief N3; design, Designer part |
| Touches | skills/designer, tests/forge/test_agent_pages.py |
| Test first | `test_designer_page_states_its_rules` (the five templates, the marking rule, Pace & Fit), `test_designer_page_links_resolve` |
| Check | `uv run pytest -q tests/forge/test_agent_pages.py` passes |
| Bar comes from | Brief N3; the owner's Designer rules (2026-11-17) |
| Depends on | M6.3 |
| Status | Waiting |

#### M6.5. The full Quality Seal check

| Field | Value |
| --- | --- |
| Slice | S20 Designer |
| Builds | `forge.seal` also fails an orphan topic, a topic taught on two days, and a gap in the days |
| Design links | Low-level design 9, the `seal` row |
| Touches | src/forge/seal.py, tests/forge/test_seal.py |
| Test first | `test_orphan_topic_fails`, `test_topic_taught_twice_fails`, `test_day_gap_fails` |
| Check | `uv run pytest -q tests/forge/test_seal.py` passes |
| Bar comes from | Brief N3 |
| Depends on | M6.4 |
| Status | Waiting |

### M7. The phase chain

Goal in the owner's words: "Each phase starts only after the one before it, a stop never loses work, and one report shows the proof"

What exists at the end: `forge next` in full, the saved evidence, the proof report, `forge doctor` with the skill links, and the settings test.

How the owner tries it: Stop a tiny course between review and video start, rerun `forge next`, then run `forge proof` and `forge doctor`.

Main check: `uv run pytest -q tests/forge` passes, and `uv run forge doctor` prints `doctor: ready`. Bar from brief N11, N12; design, Failures.

Status: Waiting

#### M7.1. `forge next` in full

| Field | Value |
| --- | --- |
| Slice | S21 Phase chain |
| Builds | `forge next` covers every phase and agent, names the revision to use, reports refreeze marks without writing them, and replays after a stop. A replay between review and video start neither loses nor doubles the hand-off |
| Design links | Low-level design 5 (writes that run twice), 6, `next` |
| Touches | src/forge/flow.py, tests/forge/test_flow.py |
| Test first | `test_replay_neither_loses_nor_doubles`, `test_next_reports_refreeze_marks` |
| Check | `uv run pytest -q tests/forge/test_flow.py` passes |
| Bar comes from | Astra's design finding 9; brief N12 |
| Depends on | M6.5 |
| Status | Waiting |

#### M7.2. The saved evidence

| Field | Value |
| --- | --- |
| Slice | S22 Proof report |
| Builds | `scripts/evidence.sh` saves, as JSON under `docs/evidence/`: the parity counts (baseline against now, for both programs), the second course's results, and the frame scores (the unchanged sample and the planted change) |
| Design links | Design, Rough math (the proof report's measures) |
| Touches | scripts/evidence.sh, docs/evidence, tests/test_evidence.py |
| Test first | `test_evidence_has_each_measure` |
| Check | `uv run pytest -q tests/test_evidence.py` passes after `scripts/evidence.sh` runs |
| Bar comes from | Design, Rough math; Astra's design finding 8 |
| Depends on | M7.1 |
| Status | Waiting |

#### M7.3. The proof report

| Field | Value |
| --- | --- |
| Slice | S22 Proof report |
| Builds | `forge proof` writes `proof.md` from the course's records and `docs/evidence/`: each expected package and video, the clean rates, test parity, the second course, frame likeness, one writer across every acceptance, and the overlap of package N's videos with package N+1's writing, each beside its threshold and its stop rule |
| Design links | Design, Rough math; low-level design 5, 9 (the one-writer row) |
| Touches | src/forge/proof.py, src/forge/cli.py, tests/forge/test_proof.py |
| Test first | `test_overlap_from_known_times`, `test_missing_video_is_listed`, `test_mixed_writers_fail` |
| Check | `uv run pytest -q tests/forge/test_proof.py` passes |
| Bar comes from | Brief N11, N12; Astra's design finding 8 |
| Depends on | M7.2 |
| Status | Waiting |

#### M7.4. `forge doctor` and the skill links

| Field | Value |
| --- | --- |
| Slice | S23 Doctor |
| Builds | `scripts/install_skills.sh` links each folder in `skills/` into the tools' skill folders. `forge doctor` runs `scripts/check.sh all` and checks that every installed skill points at this repo |
| Design links | Low-level design 6, `doctor`; L5 |
| Touches | scripts/install_skills.sh, src/forge/cli.py, tests/forge/test_doctor.py |
| Test first | `test_doctor_finds_a_stale_skill` |
| Check | `uv run pytest -q tests/forge/test_doctor.py` passes |
| Bar comes from | Low-level design L5 |
| Depends on | M7.3 |
| Status | Waiting |

#### M7.5. The settings test

| Field | Value |
| --- | --- |
| Slice | S23 Doctor |
| Builds | A test finds every setting the code reads, and checks that each is in `settings.example.toml` |
| Design links | Low-level design 7 |
| Touches | tests/test_settings.py, settings.example.toml |
| Test first | `test_every_setting_is_in_the_example` |
| Check | `uv run pytest -q tests/test_settings.py` passes |
| Bar comes from | Low-level design 7 |
| Depends on | M7.4 |
| Status | Waiting |

### M8. The proof run

Goal in the owner's words: "My motion-design course is planned in full, and its first three packages and all their videos are clean"

What exists at the end: A course repo for the front-end motion-design course: skill map, curriculum, three accepted and reviewed packages, and every video passed.

How the owner tries it: Take the quiz, approve the map and the curriculum, watch the first theory and first practical videos, then read `proof.md`.

Main check: `uv run forge proof` in the course repo shows every expected package and video clean and every threshold met. Bar from the brief's success measures; pitch must-have 9.

Status: Waiting

#### M8.1. The course and the Scout

| Field | Value |
| --- | --- |
| Slice | S25 Course planned |
| Builds | `forge course new` makes the course. A Scout thread on Opus 5.5 at xhigh asks the owner about their background, runs the quiz, reports levels, depths and hours, takes the owner's choices, and writes the skill files |
| Design links | Design, main sequence; skills/scout |
| Touches | ~/courses/<slug> (the course repo), docs/plan.md (progress log) |
| Test first | None: an agent run; its check is the code check below |
| Check | `uv run forge scout check` passes in the course repo |
| Bar comes from | Brief N1, N2 |
| Depends on | M7.5 |
| Status | Waiting |

#### M8.2. The owner approves the skill map

| Field | Value |
| --- | --- |
| Slice | S25 Course planned |
| Builds | The owner reads the map and says yes in the chat; `forge approve map --words` records it |
| Design links | Low-level design L4 |
| Touches | ~/courses/<slug>, docs/plan.md (progress log) |
| Test first | None: an approval |
| Check | `uv run forge status` shows `map_approved` |
| Bar comes from | Pitch, the owner approves both |
| Depends on | M8.1 |
| Status | Waiting |

#### M8.3. The Designer writes the curriculum

| Field | Value |
| --- | --- |
| Slice | S25 Course planned |
| Builds | A Designer thread on Opus 5.5 at xhigh writes the curriculum in the template of the chosen length; `forge design check` passes and `forge plan` writes the plans |
| Design links | Design, main sequence; skills/designer |
| Touches | ~/courses/<slug>, docs/plan.md (progress log) |
| Test first | None: an agent run |
| Check | `uv run forge design check` passes and `plans/` holds every unit |
| Bar comes from | Brief N3 |
| Depends on | M8.2 |
| Status | Waiting |

#### M8.4. The owner approves the curriculum

| Field | Value |
| --- | --- |
| Slice | S25 Course planned |
| Builds | The owner reads the curriculum and says yes; `forge approve curriculum --words` records it |
| Design links | Low-level design L4 |
| Touches | ~/courses/<slug>, docs/plan.md (progress log) |
| Test first | None: an approval |
| Check | `uv run forge status` shows `curriculum_approved` |
| Bar comes from | Pitch, the owner approves both |
| Depends on | M8.3 |
| Status | Waiting |

#### M8.5. Unit 1's package

| Field | Value |
| --- | --- |
| Slice | S26 Three packages |
| Builds | The Package Maker's orchestrator thread opens one package_generator thread (`forge writer set`), which writes U01 through the engine's flow to acceptance, and the orchestrator reviews it |
| Design links | Design, Package Maker part; skills/package_maker |
| Touches | ~/courses/<slug>, docs/plan.md (progress log) |
| Test first | None: an agent run |
| Check | `uv run python -m package_maker.pipeline status` shows U01 `package_reviewed` with 0 open conditions |
| Bar comes from | Brief N4, N5 |
| Depends on | M8.4 |
| Status | Waiting |

#### M8.6. Unit 1's videos beside unit 2's package

| Field | Value |
| --- | --- |
| Slice | S27 Their videos |
| Builds | The Video Maker's boss and its four threads make U01's videos from the reviewed revision, while package_generator writes U02. The owner gives the voice word and watches the first theory and first practical videos |
| Design links | Design, main sequence; skills/video_maker |
| Touches | ~/courses/<slug>, the drive's `forge/<slug>/`, docs/plan.md (progress log) |
| Test first | None: an agent run |
| Check | Every U01 video has `judge_done` PASS with every sheet point at 4 or more; U02 is reviewed; `forge proof` shows an overlap above zero |
| Bar comes from | Brief N8, N9, N11 |
| Depends on | M8.5 |
| Status | Waiting |

#### M8.7. Unit 3's package beside unit 2's videos

| Field | Value |
| --- | --- |
| Slice | S26 Three packages |
| Builds | package_generator writes U03 while the Video Maker makes U02's videos |
| Design links | Design, main sequence |
| Touches | ~/courses/<slug>, the drive's `forge/<slug>/`, docs/plan.md (progress log) |
| Test first | None: an agent run |
| Check | U03 is `package_reviewed` with 0 open conditions; every U02 video has `judge_done` PASS |
| Bar comes from | Brief N4, N8, N12 |
| Depends on | M8.6 |
| Status | Waiting |

#### M8.8. Unit 3's videos and the proof report

| Field | Value |
| --- | --- |
| Slice | S27 Their videos |
| Builds | The Video Maker makes U03's videos; `forge proof` writes the report |
| Design links | Design, Rough math |
| Touches | ~/courses/<slug>, the drive's `forge/<slug>/`, docs/plan.md (progress log) |
| Test first | None: an agent run |
| Check | `uv run forge proof` shows every expected package and video clean and every threshold met |
| Bar comes from | The brief's success measures |
| Depends on | M8.7 |
| Status | Waiting |

## 8. Review findings

| Check | Where to look | Result |
| --- | --- | --- |
| Every must-have leads to a slice, and every slice to sub-tasks | Sections 3 and 7 | Fail in GPT-6.2 Astra's review (T1 to T3 had no card); Pass after fix 7 (M0); Pass in the re-check |
| The skeleton is first and goes through every part | Section 2 | Fail (no frame check); Pass after fix 7 (M1.10, M1.11 and the frame step) |
| Every sub-task has a full card and fits the size rule | Section 7 | Fail (M1.21 open-ended, M4.9 three changes); Pass after fixes 3 and 7 |
| The dependency graph has no loops | Section 4 | Pass |
| The order follows every dependency and the ordering rules | Section 5 | Fail (cycles before the boundary test; G7 after the skeleton); still Fail in the re-check (findings 8 to 13) and the third check (findings 14 to 17); Pass after those fixes |
| Every main task ends in something the owner can try | Section 5 | Pass |
| The count fits the size limit | Section 5 | Pass: 24 of 40 sessions after the splits |
| Every sub-task and main task has a check with its source | Sections 6 and 7 | Fail (M6.1, M5); Pass after fixes 5 and 6 |
| The owner's rules and the five answers are in the plan | Top of the plan | Pass |

| Finding | Fixed or why it stays |
| --- | --- |
| 1. The fidelity baseline can't come from a plain export: history, audio, `bin/ffprobe` and the LeetCode course are missing | Fixed: clones at the pins (M1.3), a per-test baseline (M1.4), same result per test, outside-input tests skipped with their reason |
| 2. Import cycles fail the boundary test, and the old plan modules are deleted while `check.py`, `concepts.py`, `pipeline.py` and `done.py` still read them | Fixed: G12 goes (M1.7) and the record reader moves (M1.8) before M1.9; every reader moves (M1.19 to M1.21) before the old modules go (M1.22) |
| 3. The skeleton can't accept its fixture: the concept map, a committed candidate, full reviews, a non-empty ledger and the first unit's continuity are missing | Fixed: M1.12's fixture drafts the map, commits the candidate, carries full reviews with one planted finding and its repair; unit 1's `continuity` is `{}`; the card that completes the path removes the mark |
| 4. `--writer` breaks callers outside M3.8's paths | Fixed: M3.8 touches `pipeline.py`, `test_run.py` and the skeleton, and asserts the id in both records |
| 5. M5 can pass the 20-session stop rule with thin evidence, and the proof report reads results nobody saves | Fixed: M5.1 runs both programs' checks on tiny_sql and keeps the results; M7.2 saves parity, second-course and frame evidence for `forge proof` |
| 6. Three approved contracts lack checks: a malformed `status.json`, mixed writers, the report's confidence and overall level | Fixed: M4.8, M7.3 and M6.3 test them |
| 7. Ownership: the e2e group before any e2e test; the role pages before they exist; M4.9 three changes; no frame check in the skeleton; no card for T1 to T3 | Fixed: the e2e group passes empty; role pages move to M4.9; the exemplar command is M4.10 and the clean checkout M4.11; M1.10 and M1.11; M0.1 |
| 8. Re-check: the copied tests find their roots from their own place and at collection, and `sources.toml` points at the live originals; an original's failure can't equal a forge skip | Fixed: M1.4 records raw and expected results and points `sources.toml` at the clones; M1.5 and M1.6 set the root before collection, pass it to subprocesses, and edit test lines that find it themselves |
| 9. Re-check: deleting `capstone/verify.py` breaks `run.py`; `done.py` still takes helpers from `pipeline.py`; the copied pipeline has its own large cycle | Fixed: M1.7 touches `run.py`; M1.8 moves every helper `done.py` uses into `record_io`; the pipeline's cycle stays by the owner's word (low-level design 3) |
| 10. Re-check: the skeleton's map draft fails by design, closure needs a ledger round, and the first plan finds no engine record | Fixed: M1.12 fills the drafted titles, marks C1, writes `closure_1.md` and closes twice; M1.19 makes the empty record and fixes `test_pipeline.py` |
| 11. Re-check: G3 still borrows from the week plan; the brief still hashes `pictures.md`; G1's unit titles come too late; the stage still reads `weeks.yaml`; the script check needs `style.md` | Fixed: M1.21, M1.20, M1.25 and M1.6 |
| 12. Re-check: the strict expected failure fails the card before M1.27, and M1.27 could only unmark it | Fixed: the card that completes the path (now M1.27) removes the mark |
| 13. Re-check: M3.7 misses `test_theory_only.py`; M5.1 names commands that don't exist yet and leaves its video checks vague | Fixed: M3.7's Touches; M5.1 lists the commands and the four checks that need no voice or render, and saves each result |
| 14. Third check: moving `done.py`'s helpers cuts the copied tests' patches of `pipeline.shell` and `pipeline.now` | Fixed: M1.8 touches `test_pipeline.py` and patches the new lookup sites; `todo` stays in `pipeline.py` and is passed in |
| 15. Third check: the first `run plan` still meets the old calendar in the pause gate and a brief that reads practical and picture files | Fixed: M1.19 moves the pause gate's unit list; a new M1.20 makes the brief hold only the unit's declared files and no pictures |
| 16. Third check: deleting `topic_index.py` breaks `run.py`'s import (the capstone toolbox uses it) | Fixed: M1.22 touches `run.py` and drops the capstone toolbox with its test |
| 17. Third check: the two-stage change can't reach `STAGES`, now in `record_io.py` | Fixed: M1.24 touches `record_io.py` and `done.py` |

## 9. Surprises and decisions

The build loop adds a row when the build finds something the plan did not expect. A change to the plan needs the owner's yes.

| Date | Surprise or decision | Owner's answer | What changed in the plan |
| --- | --- | --- | --- |
| 2026-11-26 | The create_video skill's Start step reads `rules.md`, `goals.md` and `design.md` of the pipeline, which the low-level design's copy rows don't name | Yes, with the plan (owner, 2026-11-26) | M4.9 copies them to `docs/video/` with the other pages |
| 2026-11-26 | The originals pin pytest 9.0.3 and 9.2.0; the low-level design chose 9.0.3 | Yes, with the plan (owner, 2026-11-26) | One pin, 9.0.3. If a copied pipeline test needs 9.2.0, its card stops for the owner |
| 2026-11-26 | The low-level design named `BadRecord`'s raiser as one module; three readers raise it | Yes, with the plan (owner, 2026-11-26) | The error row now names `forge.record`, `package_maker.record_io` and the video flow's reader (low-level-design-8) |
| 2026-11-26 | Astra's review: the copied engine reads Git history and the pipeline's tests need audio, `bin/ffprobe` and the LeetCode course, none of which a plain export holds | Yes, with the plan (owner, 2026-11-26) | The originals are cloned at their pins (M1.3); a baseline records each test's result there (M1.4); fidelity means the same result per test, and a test lacking an outside input is skipped with its reason |
| 2026-11-26 | Astra's review: the engine freezes a brief only after the unit's concept map, reads a first unit by an empty `continuity`, and follows its agreed path only for `templates: study_master` units | Yes, with the plan (owner, 2026-11-26) | The skeleton drafts the map; `forge plan` writes an empty `continuity` for unit 1 and the `templates` flag on every unit (low-level design 5 and 5.1, low-level-design-8) |
| 2026-11-26 | Astra's review: two import cycles (`check ↔ pasted`, `pipeline ↔ done`) and readers of the old week plan in `check.py` and `concepts.py` | Yes, with the plan (owner, 2026-11-26) | G12 goes and the record reader moves before the boundary test; every reader moves before the old plan modules go |
| 2026-11-26 | Astra's re-check: the copied pipeline's in-function imports join 22 modules into one cycle, against the low-level design's no-cycle rule | Yes: the rule skips the copied video program (owner, 2026-11-26) | Low-level design 3 changed (low-level-design-8); M1.9 checks cycles in `forge` and `package_maker` only |
| 2026-11-26 | Astra's re-check: G3 has a branch for one AI Engineering week (`PF-3`) | Yes, with the plan (owner, 2026-11-26) | M1.21 removes it and lists its test |
| 2026-11-26 | T1: Chrome's DevTools virtual time alone does not hold CSS animations in new headless Chrome; a clock injected into the page, with every Web Animation paused and set from it, gives identical frames | Asked before stage 6 | Design D5 and cards M1.10 and M2.1 name the injected page clock in place of the DevTools clock, once the owner says yes |

## 10. Progress log

The build loop adds one line after each commit and each push.

| Date and time | Task | What happened | Commit or push |
| --- | --- | --- | --- |
| 2026-11-26 15:30 | M0.1 | T1, T2 and T3 passed; results and evidence in the pitch's risky-parts table. T1 found that DevTools virtual time alone does not hold animations; an injected page clock does | This commit |

## Approval

The owner approved this plan on 2026-11-26 (plan-7), after three reviews by GPT-6.2 Astra at xhigh and their 17 fixes.

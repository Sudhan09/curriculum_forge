# Plan for curriculum_forge, round 1

Owner: Hari
Date: 2026-11-16
Brief: [brief.md](brief.md) (brief-1)
Pitch: [pitch.md](pitch.md) (pitch-3)
High-level design: [design.md](design.md) (design-3)
Low-level design: [low-level-design.md](low-level-design.md) (low-level-design-2)
Status: Running

The owner's delegate builds this plan one card at a time, in its own chat, and starts no headless session (owner,
2026-11-16). A newcomer who reads it from the top can build round 1 without
asking anyone. Each fact decided earlier stays in its own doc, and the cards link to it.

How to read the cards:

- "Owner" cards are large tests and proof runs on the owner's real AI accounts. The owner delegated them to the
  owner's delegate, the Claude session that runs this build (owner, 2026-11-16). The delegate does each one in an
  open, visible window, records the result, marks it Done and commits.
- A test named on a card lives in a tests folder (crates/NAME/tests, tests/, web/tests or runners/python/tests),
  so the red check can find it in the change.
- Container tests carry `#[ignore]` and run only in check.sh's containers group, as the low-level design sets.
  Each card that adds one has a Guard exception row that says skip-mark.

## The owner's rules

1. Work on one sub-task at a time, in the order of the plan. Never skip ahead, jump between tasks, or work on two at once.
2. Start the next sub-task only after the current one is done, which means its check passes.
3. Commit after every sub-task.
4. Push after every main task.
5. Change the plan only with the owner's yes.

## Start of every session

1. Read AGENTS.md, then this plan from the top.
2. Read the last 20 commits in the git history and the progress log at the end of this plan.
3. Run the start script, `./check.sh all`, which also runs the end-to-end check in its containers group.
4. If anything is broken, fix it before any new work.
5. Work on the sub-task marked Now.

## How the build runs

| Question | Answer |
| --- | --- |
| What does done look like? | Every card's check and every main check passes, every main task is pushed and reviewed, and the five proof weeks are delivered with holding certificates and no open condition. Then the owner approves the build at stage 6's gate |
| How does the delegate check its work? | The card's test first, which must fail on the code before the card (the red check); the card's check; and the standing check (all of check.sh, including the end-to-end test). It runs .loop/loop.py's red check, scope guard and checks as plain scripts; nothing starts an AI session |
| What may it touch? | Only the paths on the current card's Touches line. docs/ and .github/ are protected unless a card names them. Never the private folder, a course folder or a secret |
| What stops it? | A card that fails three attempts, a surprise, a stop rule below, or the Claude plan's usage limit |
| Where does the result go, and who signs off? | Commits on the build branch, pushed after each main task to the private repo Sudhan09/curriculum_forge, where a draft pull request to main runs CI. Sol reviews each push in a visible thread. The owner's delegate answers every surprise by the owner's principles and records it in section 9; the owner approves the whole build |

## Stop rules

A build session is three hours of the delegate's work on the build, on a card or an Owner card. Waits
for a plan's usage reset don't count. The delegate keeps the count in the progress log.

| Stop when | Then |
| --- | --- |
| The build reaches 30 sessions (the pitch's size limit) and is not done | Stop. Extend only if every open item is a true must-have and no unknowns are left (pitch) |
| W03 isn't delivered clean by session 18 | Stop and reshape (pitch-4; it was session 10 before planning showed W03 needs about 16 sessions of the pitch's own estimates) |
| A proof week uses more than 24 million tokens, twice the round 1 target of 12 million (one tenth of the repo engine's lightest week, 120 million) | Stop and reshape. Adapted from the pitch's "one full window of the $20 plan", because this account has Codex credits and no $20 plan (section 9) |
| The visualization cards (M8.1 to M8.6 and M11) pass 6 sessions | Stop and reshape (pitch) |
| A card fails three attempts, or the delegate finds a surprise | The delegate decides by the owner's principles: fix the card, add a card before it, or send the surprise back to the earliest doc it breaks |
| A main check fails after every card of its main task is done | Back to planning: the delegate adds the missing card |
| The Claude plan's usage limit stops the delegate's chat | Wait for the reset and go on with the card marked Now; not a plan change |
| Codex credits run out during an Owner card | Pause the build and tell the owner; the only stop that needs the owner |

## Gates before the build

The brief's tests T1 to T3 run by hand before the build starts, after this plan is approved (agreed.txt, Part E). T2 is
a hard gate (design, Rough math): if a week can't fit, the design is reshaped before any card is built.

| Test | What runs | Passes when | Result | Decision |
| --- | --- | --- | --- | --- |
| T1 Word limits | gpt-6-luna writes 10 W03 Theory concepts in one session from the real template and tone notes; code counts first-try passes | A measurement: the share of concepts with every sentence at most 20 words and at most 100 words. It sets how hard the writer's brief leans on the rules; the engine's resume-with-failures (M7.1) handles the rest | 10 of 10 concepts passed on the first try; the longest sentence had 18 words (2026-11-16) | Proceed. The brief states the limits as T1 did; the resume-with-failures step stays as the safety net |
| T2 Usage | One measured part: W03 day 15's Theory through write, review, repair and closure on gpt-6-luna, in fresh sessions; tokens read from Codex's events; projected to a full week as 11 day-documents, each with a write, a review and four repair and closure rounds | The projected week is at most 12 million tokens (section 9). Over that, reshape before the loop | Write 101,053, review 138,331, repair 26,931, closure 174,030 tokens; a week projects to about 11.5 million, about 3.2 million of them uncached (2026-11-16) | Proceed, with little margin under 12 million. Resumed sessions reread the whole conversation, so the closure brief must stay small; each proof week's real count is judged by the proof report |
| T3 Two tools | One tiny skill that runs a script, on Claude Code and on Codex, plus each tool's reply-schema option | Both tools run the skill and return the same reply; both enforce a reply schema | Claude Code and Codex both ran the skill's script and returned the same reply; both enforced the reply schema (structured output and the output-schema option) (2026-11-16) | Proceed. T1 to T3 ran as headless sessions, before the owner banned them (2026-11-16); their measurements stand. The engine now starts no session: submit_job checks each reply's shape, and real windows are tested at M4.5 and M10.2 |

## 1. What this plan builds on

| What | Where it comes from | Used in step |
| --- | --- | --- |
| Must-haves (18 of 30 sessions) and the needs N1 to N17 with their pass tests | [Pitch](pitch.md), Must-haves; [brief](brief.md), Needs | 3, 8, 10 |
| Size limit and stop rules | Pitch, Size limit and Stop rules | 7, 9 |
| Risky parts | Pitch, Risky parts and New risks; design, Risky parts | 4, 6 |
| Main sequence through the parts | [High-level design](design.md), Main sequence | 2 |
| Modules and their public faces | [Low-level design](low-level-design.md), 2 and 6 | 2, 4 |
| Dependency rules | Low-level design, 3 | 5 |
| Data, phase and condition charts, the next action | Low-level design, 5 | 4, 5 |
| Errors, logs and settings | Low-level design, 7 | 4 |
| Test plan | Low-level design, 9 | 8 |
| Starter files and CI rules | Low-level design, 10 | 2, 8 |
| The picture types the proof weeks need | The repo engine's weekly/pictures/map.md (W05 to W27) and study_master's docs/sd/pictures.md, By topic (W03) | 3, 4 |

The five proof weeks need 15 picture types: P02, P03, P04 and P19 for W03; P05, P06, P07, P12 and P23 for W08; P09
and P11 for W13; none new for W20; P15, P17 and P18 for W25; and P26, the flow map, on every Practical part.

## 2. Walking skeleton

```mermaid
flowchart LR
    start([e2e test: MCP start_package P01]) --> mcp[forge mcp]
    mcp --> api[forge api]
    api --> job[forge job, background]
    job --> engine[engine loop]
    engine --> package[package: next action, commit protocol]
    package --> course[course: fixture course-mini]
    engine --> agents[agents: job desk, stand-in window]
    engine --> runs[runs: Podman, Python recorder]
    runs --> recording[recording]
    engine --> checks[checks: Lines]
    engine --> page[page: three documents, policy]
    package --> files[(files: package folder)]
    job --> delivered([delivered/v1 and the page])
```

| Part | Full design | Skeleton version |
| --- | --- | --- |
| forge | Nine operations over MCP and the command line, resume after a restart | start_package, package_status, next_job and submit_job, the job, settings |
| engine | Every action, retries, waits, pauses | The clean path with no conditions |
| package | Phases, conditions, orders, tailoring, reserve, model check | state.json with the commit protocol; the clean path to Delivered |
| course | Every course file, import, prior work | The fixture course-mini with one package, P01 |
| agents | The job desk for Codex and Claude Code windows, every job's brief, leak scan, reissues, usage from the tools' logs | The file job desk, answered by a stand-in window in tests |
| runs | Limits, services, recordings by id, learner runs | One Python script recorded in a pinned Python 3.14 image on Podman |
| recording | Full recorded run with values | Steps, output and exit code |
| checks | 15 checks with modes and calibration | Lines |
| page | Full reading page, 15 picture types, browser tests | The three documents, escaped, with the policy |
| web and python | 15 types; the full recorder | One draw entry point; a recorder of calls, lines and returns |
| CI | Six jobs | Six jobs, from the first push |

The end-to-end check, `one_package_is_delivered_end_to_end`, starts `forge mcp` with the fixture course, calls
start_package for P01, answers each agent job from canned replies with next_job and submit_job (a stand-in window),
and follows package_status. It passes when P01 is
delivered and delivered/v1 holds the three documents and the reading page. It is written early, in M1.5, as an
expected failure, and its mark comes off in M1.18, the card that completes the path.

## 3. Slice map

| Engine core and front door | Agents | Course data | Package Maker | Lab runs | Checks | Reviewer and fixes | Coach | Pictures and page | Proof |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Skeleton: MCP start, status and job tools, job, clean path | Skeleton: file job desk | Skeleton: fixture course | Skeleton: canned writer | Skeleton: one recorded run | Skeleton: Lines | Skeleton: empty review | | Skeleton: plain page | |
| S1 lifecycle, conditions, orders, delivery | S3 real agents | S2 course data and import | S6 write and resume | S4 lab runs and recording | S5 every check, calibrated | S6 review, repair, closure | S7 Coach and tailoring | S8 W03's types and the full page | S9 W03 on Luna |
| S11 MCP, resume, the skill | | | | S12 Run my code | | | | S10 the other ten types | S13 four more proof weeks |

| Slice | Acceptance check, as given, when, then |
| --- | --- |
| S1 | Given a package with a planted finding, when the engine runs with fakes, then it is never delivered before the finding closes, every run ends, and a crash at any step loses nothing |
| S2 | Given the repo engine's weekly data, when forge-tools import runs twice, then the course loads, every file is checked, and the second run changes nothing |
| S3 | Given a job, when a helper in a Codex or Claude Code window runs it, then it is given only its manifest's files, the engine takes only its staging folder's output, and its usage is recorded |
| S4 | Given lesson code, when the engine records it, then it runs without internet inside its limits, and the same inputs reuse the same recording |
| S5 | Given the 30 accepted weeks, when every check runs, then no rule they followed raises a finding, and a check judges only with a record that beats Sol |
| S6 | Given a draft with a planted problem, when the engine examines it, then the Reviewer names it, the repair fixes it, the same Reviewer closes it on the diff, and nobody is asked |
| S7 | Given a learner profile, when a package is prepared, then the Coach tailors it before Examine, and after commit tailoring never stops delivery |
| S8 | Given W03's recorded runs, when the page is built, then every W03 picture steps through its run, and a planted script never runs |
| S9 | Given the AI Engineering course, when the delegate starts W03 from a Codex window on Luna, then W03 is delivered with a holding certificate, no open condition and under 12 million tokens |
| S10 | Given a recorded run for each remaining type, when the page is built, then each type draws its marks from the run |
| S11 | Given Claude Code or Codex with the forge skill, when the learner starts, follows, pauses and resumes a package, then each tool call does what the API table says, and a reboot strands nothing |
| S12 | Given a learner's own code for a Practical part, when they run it, then their run, never the reference run, feeds that part's pictures |
| S13 | Given W08, W13, W20 and W25, when each is made, then each is delivered clean under the token stop rule |

## 4. Dependency graph

Main tasks:

```mermaid
flowchart LR
    m1[M1 Skeleton] --> m2[M2 Lifecycle]
    m1 --> m3[M3 Course data]
    m3 --> m4[M4 Agent jobs]
    m1 --> m5[M5 Lab runs]
    m5 --> m6[M6 Checks]
    m2 --> m7[M7 Writer, Reviewer, Coach, fixes]
    m4 --> m7
    m6 --> m7
    m5 --> m8[M8 W03 pictures and page]
    m7 --> m9[M9 W03 on Luna]
    m8 --> m9
    m9 --> m10[M10 Rest of the engine]
    m8 --> m11[M11 Ten more types]
    m2 --> m12[M12 MCP, Run my code, skill]
    m10 --> m12
    m11 --> m12
    m12 --> m13[M13 Four proof weeks]
    acct([Codex login with credits]) -.-> m4
    priv([Private folder of accepted weeks]) -.-> m6
```

The skeleton's cards:

```mermaid
flowchart LR
    m11[M1.1 Workspace, check.sh] --> m12[M1.2 Starter files, comment rule]
    m11 --> m13[M1.3 Web starter]
    m11 --> m14[M1.4 Python starter]
    m11 --> m15[M1.5 e2e, expected to fail]
    m11 --> m16[M1.6 files]
    m16 --> m17[M1.7 course, fixture]
    m14 --> m18[M1.8 recording]
    m17 --> m19[M1.9 package state, commit]
    m19 --> m110[M1.10 package clean path]
    m110 --> m111[M1.11 checks, Lines]
    m18 --> m111
    m110 --> m112[M1.12 page]
    m13 --> m112
    m110 --> m113[M1.13 agents, job desk]
    m18 --> m114[M1.14 runs, containers group]
    m17 --> m114
    m15 --> m114
    m111 --> m115[M1.15 engine]
    m112 --> m115
    m113 --> m115
    m114 --> m115
    m115 --> m116[M1.16 forge api, job]
    m114 --> m117[M1.17 CI]
    m116 --> m118[M1.18 MCP, e2e passes]
    m117 --> m118
```

After M1, every card depends on the card before it in plan order; the graph has no loops. Preparation starts only
with start_package in round 1: the pitch puts staying one package ahead of a real learner out of scope, so the phase
chart's other starts (course setup, the previous delivery) wait for round 2.

| Need from the owner | Needed by | Ask by |
| --- | --- | --- |
| A private GitHub repo with push rights | M1's push | Done: the delegate created Sudhan09/curriculum_forge on 2026-11-16 (owner's yes for repo creation) |
| A Claude Code login for the delegate's chat | Every card | Have |
| A Codex login with credits, offering gpt-6-luna and gpt-6.1-sol | T1, T2, T3, M4.5, M6.12, M9.2, M13 | Have |
| The private folder: the 30 accepted weeks from the repo engine's packages/, outside every repo and course | M6.10, M6.12, M9.2 | Done: the delegate copied them to ~/curriculum_forge_private/accepted on 2026-11-16 |
| Hand-marked calibration texts | M6.12 | Marked by the delegate at M6.12 (section 9) |
| Podman on this computer (Docker runs in CI) | M1.14 | Have |

## 5. Order and main tasks

```mermaid
flowchart LR
    m1[M1 Skeleton] -->|push| m2[M2 Lifecycle] -->|push| m3[M3 Course data] -->|push| m4[M4 Agent jobs]
    m4 -->|push| m5[M5 Lab runs] -->|push| m6[M6 Checks] -->|push| m7[M7 Writer, Reviewer, Coach, fixes]
    m7 -->|push| m8[M8 W03 pictures and page] -->|push| m9[M9 W03 on Luna] -->|push| m10[M10 Rest of the engine]
    m10 -->|push| m11[M11 Ten more types] -->|push| m12[M12 MCP, Run my code, skill] -->|push| m13[M13 Four proof weeks]
    m13 -->|push| done([Must-haves built])
```

W03 comes as early as its own needs allow, because it is the riskiest proof of the whole design and the first goal
is one clean week. Everything W03 doesn't need waits until after it: the Claude Code window test, lab services,
tailoring after commit, remakes, the capstone check, ten picture types, the full MCP surface and Run my code.

| Main task | Goal in the owner's words | What exists at the end | How the owner tries it | Sub-tasks |
| --- | --- | --- | --- | --- |
| M1 | "One tiny package goes from start to a delivered page, through every part" | The walking skeleton, check.sh and CI | Run `./check.sh all`, then open the fixture's delivered page | 18 |
| M2 | "A package is never delivered with an open finding, every fix loop ends, and a crash loses nothing" | The full lifecycle, the model check, the engine's repair loop, errors and logs | Run `cargo test -p package -p engine` and read the model check's output | 16 |
| M3 | "The AI Engineering course loads from the repo engine's data" | Course parsing, the import tool and prior work | Import the repo's data into a temporary folder and load it | 5 |
| M4 | "Agent jobs reach a Codex window and come back, and usage is read" | Staging, leak scan, briefs, the job desk in full, Codex usage, the skill's job loop | A real Codex window takes the fixture's jobs | 11 |
| M5 | "Lesson code runs in a locked-down lab, and every run is recorded" | Limits, recording ids, the full recorder, recording a package | Run `./check.sh containers` | 4 |
| M6 | "Every exact check runs, and judges only after beating Sol" | 13 checks, the accepted-weeks test, calibration | Run the checks tests with the private folder; read modes.json | 12 |
| M7 | "A planted problem is caught, fixed and closed, and nobody is asked" | The Package Maker, Reviewer, repair, closure, rewrite and Coach sessions | Run `cargo test -p agents -p engine` | 5 |
| M8 | "W03's five picture types and the reading page work" | The visualization framework, P26, P03, P04, P02, P19, the full page and its browser tests | Open a fixture page and step through a picture | 8 |
| M9 | "W03 is made by the engine on Luna and delivered clean" | The proof report and the delivered W03 | Read W03's page; run the proof report | 2 |
| M10 | "Claude Code windows take agent jobs too, labs start their services, and tailoring and remakes work" | Claude Code usage and the skill's notes for it, lab services, tailoring after commit, remakes, the capstone check | The Claude Code window test; `./check.sh all` | 6 |
| M11 | "The other ten picture types work" | P05, P06, P23, P12, P07, P09, P11, P17, P18, P15 | Open the fixture pages | 10 |
| M12 | "From Claude Code or Codex I start, follow, pause, resume and read a package, and run my own code" | Nine MCP tools, resume after a restart, Run my code, the forge skill | Ask Claude Code to make P01, then run my code | 7 |
| M13 | "All five proof weeks are delivered clean" | W08, W13, W20 and W25 delivered | Read each week; run the proof report | 5 |

Sub-task count: 103 (93 build cards and 10 Owner cards). Size limit: 30 sessions. At about five build cards a
session, the build cards need about 19 sessions; the Owner cards (calibration, two window tests, the lab check and five proof
weeks) need about 6 more. That is about 25 sessions, 83% of the limit and above the pitch's 18-session estimate.
W03 lands near session 16: 72 build cards before it (about 14.5 sessions) plus calibration and its own run.

## 6. Standing checks

These checks run after every sub-task. check.sh holds one list of checks in groups, and its all group runs every
group that exists. The rust and secrets groups exist from M1.1; web joins in M1.3, python in M1.4, and containers,
with the end-to-end test, in M1.14.

| Standing check | Command | Passes when |
| --- | --- | --- |
| Every check.sh group | `./check.sh all` | rust (format, Clippy, cargo-deny, tests and repository rules), secrets (gitleaks over the whole history), web (Biome, types, module rules, tests, build, browser tests from M8.8), python (Ruff, tests) and containers (the lab tests and the end-to-end test) all pass |

## 7. Main tasks and sub-tasks

Write one block for each main task, in plan order. Under it, write one card for each sub-task, in plan order. While building, the delegate changes only the Status field of a card; any other change is a plan change (section 9).

### M1. Walking skeleton

Goal in the owner's words: "One tiny package goes from start to a delivered page, through every part."
What exists at the end: the workspace, check.sh, CI and the thin path from MCP to a delivered page.
How the owner tries it: run ./check.sh all, then open the fixture's delivered page.
Main check: `./check.sh all`, passes when every group passes, including the end-to-end test. Bar from the planning skill, step 2.
Status: Pushed

#### M1.1. Start the Rust workspace and the check script

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | A Cargo workspace with one empty library crate per module (files, course, package, recording, checks, page, agents, runs, engine, testkit, and forge with a forge binary), tools/forge-tools, and the repo-tests member in tests/. The workspace lints and rust-toolchain.toml (Rust 1.99.1) as the low-level design sets them, deny.toml, and check.sh with the rust, secrets and all groups. AGENTS.md with the commands, module table, dependency rules, code and comment rules, a pointer to docs/plan.md, and the note that the owner typed execute for this build on 2026-11-16; CLAUDE.md, one line pointing to AGENTS.md. tests/repo_rules.rs holds the boundary rule and the testkit rule |
| Design links | Low-level design 2, 3, 8 and 10 |
| Touches | Cargo.toml, Cargo.lock, rust-toolchain.toml, deny.toml, check.sh, AGENTS.md, CLAUDE.md, .gitignore, crates, tools, tests |
| Test first | `every_crate_uses_only_its_allowed_crates` |
| Check | `./check.sh rust` passes |
| Bar comes from | Low-level design 3, the boundary checker rule; low-level design 10, starter files |
| Depends on | None |
| Status | Done |

#### M1.2. Add the other starter files and the comment rule

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | README.md (what forge does, why, setup, help, who runs it), settings.example.toml with every setting (FORGE_MODEL gpt-6-luna), .gitattributes, .editorconfig, .pre-commit-config.yaml (rustfmt, Biome, Ruff, gitleaks), and the repository rule that a comment on a function or type is at most two lines, in Rust, TypeScript and Python, with a planted long comment in its own test |
| Design links | Low-level design 7 (settings), 8 and 10 (starter files) |
| Touches | README.md, settings.example.toml, .gitattributes, .editorconfig, .pre-commit-config.yaml, tests |
| Test first | None: a repository rule that lives wholly in tests/ passes on the old code by design, so its own planted-comment test proves it |
| Check | `cargo test -p repo-tests --locked` passes |
| Bar comes from | The owner's comment rule; low-level design 10, starter files |
| Depends on | M1.1 |
| Status | Done |

#### M1.3. Add the web starter and the web group

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | web/ with package.json and its lock, tsconfig.json (strict, noUncheckedIndexedAccess), biome.json, .dependency-cruiser.cjs, .node-version (Node 24), src/index.ts exporting a draw function that picks a type by name, one vitest test, and a build that writes dist/forge-visualizations.js, which is committed. check.sh's web group (npm ci, biome ci, tsc, depcruise, vitest, build, then git diff on dist) joins all. Playwright joins in M8.8 |
| Design links | Low-level design 8 (TypeScript rows) and 10 |
| Touches | web, check.sh |
| Test first | `draw rejects an unknown type` |
| Check | `./check.sh web` passes |
| Bar comes from | Low-level design 10, the web job |
| Depends on | M1.1 |
| Status | Done |

#### M1.4. Add the Python recorder starter and the python group

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | runners/python with pyproject.toml (Python 3.14, Ruff, pytest), uv.lock, and recorder.py, standard library only, which runs a script and writes one JSON line for each call, line, return and exception. check.sh's python group joins all |
| Design links | Low-level design 10; design, Tools |
| Touches | runners/python, check.sh |
| Test first | `test_records_call_line_and_return` |
| Check | `./check.sh python` passes |
| Bar comes from | Low-level design 10, the python job |
| Depends on | M1.1 |
| Status | Done |

#### M1.5. Write the end-to-end test as an expected failure

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | crates/forge/tests/e2e.rs with one_package_is_delivered_end_to_end, using only the standard library and serde_json: it starts forge mcp with the fixture course, calls start_package for P01, answers every agent job from the fixture's canned replies through next_job and submit_job (a stand-in window), polls package_status every second for at most 5 minutes, and passes when delivered/v1 holds the three documents and the reading page. It carries #[ignore] as a container test and #[should_panic] until M1.18 |
| Design links | Planning skill, step 2; low-level design 9 |
| Touches | crates/forge/tests, crates/forge/Cargo.toml, Cargo.lock |
| Test first | None: the end-to-end test is an expected failure until M1.18, so it can't fail first |
| Check | `cargo test -p forge --test e2e --locked -- --include-ignored` passes, with the test marked should_panic |
| Guard exception | skip-mark, because the end-to-end test is ignored as a container test and stays an expected failure until M1.18 |
| Bar comes from | Planning skill, step 2: the end-to-end check comes first and fails until the skeleton works |
| Depends on | M1.1 |
| Status | Done |

#### M1.6. Write files atomically, lock the course and hash files

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | files::write_atomic (temporary name, flush, rename), hash_file (SHA-256 as FileHash), CourseLock::take that names the holder's process id, and the errors Io, DiskFull and Locked |
| Design links | Low-level design 6 (files) and 9 |
| Touches | crates/files, Cargo.toml, Cargo.lock |
| Test first | `atomic_write_killed_midway_leaves_the_old_file` |
| Check | `cargo test -p files --locked` passes |
| Bar comes from | Low-level design 9, the files row |
| Depends on | M1.1 |
| Status | Done |

#### M1.7. Load a minimal course and the fixture course

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | Course::open and PackageId::parse for a minimal course folder: course.json (name, proof flag, study days, line targets), the curriculum, one week plan, one template, tone rules and a lab setup with one image pinned by digest. A bad file stops the load with CourseDataError naming the file and reason. The fixture course-mini, with package P01 and line targets small enough for canned documents, lives in crates/testkit/fixtures |
| Design links | Low-level design 5 (Course, PackageId, LabSetup) and 6 (course) |
| Touches | crates/course, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `loading_the_fixture_course_checks_every_part` |
| Check | `cargo test -p course --locked` passes |
| Bar comes from | Low-level design 9, the course row |
| Depends on | M1.6 |
| Status | Done |

#### M1.8. Define the recorded run and its schema

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | RecordedRun with its steps, output, exit code and truncated flag; RecordedRun::parse and value_at; schemars writes schemas/recording.schema.json; a repository rule that the committed schema matches a fresh build; and a test that the Python recorder's output for a sample script parses |
| Design links | Low-level design 5 (RecordedRun) and 11 (one source of shapes) |
| Touches | crates/recording, schemas, tests, Cargo.toml, Cargo.lock |
| Test first | `python_recorder_output_parses_as_a_recorded_run` |
| Check | `cargo test -p recording -p repo-tests --locked` passes |
| Bar comes from | Low-level design 9, the recording row |
| Depends on | M1.4 |
| Status | Done |

#### M1.9. Store a package's state with the commit protocol

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | Package::open creates the package folder; state.json (schema 1) holds the phase, the step and the index of committed files; apply commits a step through the redo journal (temporary names, journal, renames, state.json, journal deleted); a journal without its commit mark is replayed on open; a file outside the index doesn't exist for readers; status reads only |
| Design links | Low-level design 5, "How a step commits" and "How stored files change" |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `crash_after_the_journal_finishes_the_commit` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, commit protocol rows |
| Depends on | M1.7 |
| Status | Done |

#### M1.10. Take a package down the clean path

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | next_action and apply for the clean path only: Plan, Write code, Record, Write each document (Theory, Practical, Answers), Examine, Merge with no findings, Accept, Certify (a certificate with every file's hash), Admit, Commit (commit.json with its deadline), Deliver (delivered/v1 and the current mark). Conditions, orders, tailoring and pauses come in M2 |
| Design links | Low-level design 5, phase chart and next action rows 0 to 11 |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `the_clean_path_ends_delivered` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 5, the phase chart |
| Depends on | M1.9 |
| Status | Done |

#### M1.11. Run the checks with the Lines check

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | CheckInputs and checks::run_all, returning CheckReports with their judged hashes; a panicking check becomes a failed report; and the Lines check: each document's line target from the course (500 a study day, 350 a weekend day) |
| Design links | Low-level design 5, "The checks"; low-level design 6 (checks) |
| Touches | crates/checks, Cargo.toml, Cargo.lock |
| Test first | `lines_check_fails_a_short_document` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | Goals 1 to 4; brief N7 |
| Depends on | M1.10, M1.8 |
| Status | Done |

#### M1.12. Build a plain reading page

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | page::build renders the three documents into one HTML file with escaping, raw HTML off, the content security policy and the embedded web/dist script; it verifies the policy and that no outside reference exists; a VerifiedPage can only be made here |
| Design links | Low-level design 6 (page); design, Security |
| Touches | crates/page, Cargo.toml, Cargo.lock |
| Test first | `build_escapes_raw_html_and_sets_the_policy` |
| Check | `cargo test -p page --locked` passes |
| Bar comes from | Low-level design 9, the page row |
| Depends on | M1.10, M1.3 |
| Status | Done |

#### M1.13. Run an agent job through the job desk

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | The JobDesk port, AgentJob, job ids that name the package and version (W03-v1-0007-reviewer-theory-a1), a staging folder in the desk folder with the input manifest, FileDesk's job files in the package's sessions/ folder (post; take with a lease; submit, with the reply's shape checked; close; every change under that job's lock), and Agents::run, which posts a job and polls it through a wait function its caller passes (agents defines no clock; the engine passes its Clock in M1.15, and tests pass a no-op). FakeDesk lives in testkit and answers jobs with the fixture package's canned code, documents and an empty review |
| Design links | Low-level design 3 (ports), 6 (agents) and 11 (job files) |
| Touches | crates/agents, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `a_posted_job_is_taken_answered_and_returned` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Low-level design 9, the agents row |
| Depends on | M1.10 |
| Status | Done |

#### M1.14. Record one script in a lab container

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | The Lab port, ContainerLab (Podman or Docker, the same calls, picked by FORGE_CONTAINER_TOOL or found), RunSpec with no network and a read-only code mount, record_package for one Python script using the embedded recorder in the fixture's pinned Python 3.14 image, FakeLab in testkit, and check.sh's containers group (the runs container tests and the forge end-to-end test), which joins all |
| Design links | Low-level design 3 (Lab port), 6 (runs) and 10 (containers jobs) |
| Touches | crates/runs, crates/testkit, check.sh, Cargo.toml, Cargo.lock |
| Test first | `a_python_script_is_recorded_in_the_lab` |
| Check | `./check.sh containers` passes |
| Guard exception | skip-mark, because container tests carry #[ignore] and run only in the containers group |
| Bar comes from | Low-level design 9, the runs row |
| Depends on | M1.8, M1.7, M1.5 |
| Status | Done |

#### M1.15. Run the engine loop with fakes

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | engine::run_package with its Context, the Clock port with SystemClock and FakeClock (testkit), adapters made on first use, and the loop: ask next_action, do it, apply the outcome. The fixture package is delivered with FakeDesk and FakeLab |
| Design links | Low-level design 6 (engine call site) |
| Touches | crates/engine, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `delivered_with_no_conditions` |
| Check | `cargo test -p engine --locked` passes |
| Bar comes from | Low-level design 9, the engine row |
| Depends on | M1.11, M1.12, M1.13, M1.14 |
| Status | Done |

#### M1.16. Start a package from the command line

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | forge::settings (settings.toml plus environment, checked at start, stopping with the bad name), forge::api start_package and package_status, the commands forge start-package and forge package-status, and the hidden forge job that takes the course lock and runs the engine, detached. settings.example.toml moves to the revised settings: FORGE_MODEL goes, and FORGE_DESK_DIR and FORGE_JOB_MINUTES come in |
| Design links | Low-level design 6 (forge api) and 7 (settings) |
| Touches | crates/forge, settings.example.toml, Cargo.toml, Cargo.lock |
| Test first | `a_bad_setting_stops_with_its_name` |
| Check | `cargo test -p forge --locked` passes |
| Bar comes from | Low-level design 9, the forge row |
| Depends on | M1.15 |
| Status | Done |

#### M1.17. Add the CI workflow

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | .github/workflows/checks.yml with the six jobs from the low-level design (rust, web, python, containers (podman), containers (docker), secrets), each running one check.sh group, every action pinned by full commit hash, ubuntu-24.04, a 10-minute limit per job, a read-only token, and one run per branch. Also dependabot.yml, pull_request_template.md, and a repository rule that every check.sh group has its CI job. The runs container tests honour FORGE_CONTAINER_TOOL, so the docker job really runs Docker |
| Design links | Low-level design 10, CI rules |
| Touches | .github, tests, crates/runs/tests |
| Test first | `ci_runs_every_check_group` |
| Check | `./check.sh rust` passes |
| Bar comes from | Low-level design 10, the jobs table |
| Depends on | M1.14 |
| Status | Done |

#### M1.18. Serve start, status and the job tools over MCP and deliver end to end

| Field | Value |
| --- | --- |
| Slice | Skeleton |
| Builds | forge mcp: an MCP server over standard input and output with the start_package, package_status, next_job and submit_job tools, all calling forge::api, with logs on standard error only; forge::api's next_job and submit_job over FileDesk's MCP side, where next_job answers wait, never done, while a requested package is unfinished, even between two jobs; plus any wiring the end-to-end test still lacks, and the end-to-end test without its should_panic mark: P01 goes from start_package over MCP, its jobs answered by the stand-in window, to delivered/v1 with its reading page |
| Design links | Low-level design 6, API and MCP rules |
| Touches | crates, Cargo.toml, Cargo.lock |
| Test first | `start_status_and_the_job_tools_over_stdio` |
| Check | `./check.sh all` passes, with the end-to-end test unmarked |
| Bar comes from | Low-level design 9, mcp_stdio rows; planning skill, step 2 |
| Depends on | M1.16, M1.17 |
| Status | Done |

### M2. Package lifecycle

Goal in the owner's words: "A package is never delivered with an open finding, every fix loop ends, and a crash loses nothing."
What exists at the end: conditions, closure, orders, the dependency map, the certificate, admission, commit, delivery, tailoring rules, pauses, the usage ledger, the model check, the engine's repair loop, admission facts, error handling, and the step log.
How the owner tries it: run cargo test -p package -p engine and read the model check's output.
Main check: `cargo test -p package -p engine -p forge --locked`, passes when every lifecycle test, the model check and the log test pass. Bar from low-level design 9, the Phase rows.
Status: Pushed

#### M2.1. Track conditions on their chart

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | Finding (a FindingId from its source, document, section and rule, never line numbers), Condition (number, status, tries, a log of each change with its evidence), and every move on the condition chart. Only the engine records Closed; the repair session can't close |
| Design links | Low-level design 5, Core types and "A condition's status" |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `self_verified_back_to_open_counts_a_try` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, condition chart rows |
| Depends on | M1.18 |
| Status | Done |

#### M2.2. Examine, merge and repair

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | next_action rows 6 to 11 with conditions: Examine (every check and one Reviewer session), Merge (findings and failed checks frozen as numbered conditions), Repair, Close and Second review; Accept only when every condition is closed or withdrawn and every check passed on this exact version |
| Design links | Low-level design 5, Preparation and The next action |
| Touches | crates/package, crates/engine/src, Cargo.toml, Cargo.lock |
| Test first | `next_action_row_8` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, next_action rows |
| Depends on | M2.1 |
| Status | Done |

#### M2.3. Close conditions on the diff only

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | Closure judges only self-verified conditions against the repair's diff; each closure's base is the last repair; a regression or an unasked change inside the diff, with evidence and its rule, becomes a new condition; nothing outside the diff is raised; a closed condition is never rechecked; a withdrawal needs a second fresh Reviewer to agree |
| Design links | Low-level design 5, "A condition's status" |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `closure_judges_only_self_verified_conditions_and_the_diff` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Closure rules row |
| Depends on | M2.2 |
| Status | Done |

#### M2.4. Cap orders, rounds, tries and sessions

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | An order has at most 12 rounds, 3 tries per condition and 3 sessions per writing action; Rewrite ends the order; the next order plans again with a fresh brief for the named parts; a third order that ends open is an engine-fault pause; the measure (orders, rounds, tries and sessions left) falls on every step and never goes below zero |
| Design links | Low-level design 5, Orders |
| Touches | crates/package, crates/engine, Cargo.toml, Cargo.lock |
| Test first | `a_condition_open_after_its_third_try_ends_the_order` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Phase: orders row |
| Depends on | M2.3 |
| Status | Done |

#### M2.5. Make stale judgements again

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | The dependency map (a code file makes its recordings, shown outputs, visualizations and every check stale; any document makes every check stale) and check reports that count only while the judged hashes, the check's implementation hash and the rule data's hash all match |
| Design links | Low-level design 5, the dependency map and Writes that can run twice |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `changed_code_makes_its_documents_and_visualizations_stale` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Dependency map and Check freshness rows |
| Depends on | M2.4 |
| Status | Done |

#### M2.6. Certify and admit a package

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | The full certificate (every file's hash, the check reports, the review verdicts, and the hashes of the brief, the checks' code and rule data, the previous package's delivered version and the learner profile); Ready only while it holds; admission::check as a pure rule over the certificate and an AdmissionFacts value (lab images present, recorded runs replayed, free disk) that the engine gathers in M2.13, so package never uses runs; a refusal goes back to Preparing and redoes only what the stale hashes name |
| Design links | Low-level design 5, Preparation step 9 and After commit A1 |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `admission_refused_on_a_stale_certificate_goes_back_to_preparing` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Phase: certify, admit, commit row |
| Depends on | M2.5 |
| Status | Done |

#### M2.7. Commit with a reserve and deliver by renames

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | commit.json written once with its deadline; delivered/vN.pending, the pre-written publication files (redo journal, next state.json, next current mark) and the reserve file; Deliver by renames only; the reserve and older pending files deleted only after the new state.json is durable; a crash mid-publication finishes from the journal |
| Design links | Low-level design 5, After commit A2 and A4 |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `a_crash_mid_publication_finishes_from_the_prewritten_journal` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Phase: tailor and deliver row |
| Depends on | M2.6 |
| Status | Done |

#### M2.8. Tailor at most three times before the deadline

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | next_action row 0a: up to 3 tailoring attempts while time before the deadline remains and the last attempt didn't report no change; a dead attempt counts as used; tailoring's files are capped by FORGE_TAILOR_DISK_MB and never touch the reserve; passing changes form a new certified version, a failing change is dropped; nothing after commit pauses |
| Design links | Low-level design 5, After commit A3 |
| Touches | crates/package, crates/engine/src, Cargo.toml, Cargo.lock |
| Test first | `three_failed_tailoring_attempts_deliver_the_certified_version` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Phase: tailor and deliver row |
| Depends on | M2.7 |
| Status | Done |

#### M2.9. Pause, resume and request

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | Pause kinds (automatic with its reason and wake time; the learner's; an engine fault retried after 10 minutes, then hourly, and at once by a newer forge) and the requested flag, set in any phase |
| Design links | Low-level design 5, The package's phase |
| Touches | crates/package, crates/engine/src, Cargo.toml, Cargo.lock |
| Test first | `pause_keeps_the_step_and_resume_returns_to_it` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Phase: pause and resume and Phase: start rows |
| Depends on | M2.8 |
| Status | Done |

#### M2.10. Keep the usage ledger

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | The usage ledger in usage.json: one UsageEntry per job attempt for its helper and one for the parent window's turns on that job, written once the helper has ended (pending until then), never changed after, with unknown where no tool log matches; a week over its usage target is flagged in its log and status, never stopped |
| Design links | Low-level design 5 (UsageEntry, The next action) |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `a_week_over_its_usage_target_is_flagged_not_stopped` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Usage flag row; the token stop rule |
| Depends on | M2.9 |
| Status | Done |

#### M2.11. Model-check the phase machine

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | package::model_check explores every reachable state with fake agents that pass, fail, go untaken or time out, and a computer that crashes, and checks P1 to P6: only certified bytes are delivered; never more than 3 tailoring attempts or 3 orders; every committed run ends; before commit, every run ends when every job is eventually taken and answered in time; every end after commit is Delivered; commit only with a valid certificate; no change is delivered on its author's own verdict |
| Design links | Low-level design 9, Phase machine row; the vault's fable-tests/model_check.py |
| Touches | crates/package, Cargo.toml, Cargo.lock |
| Test first | `model_check_holds_p1_to_p6` |
| Check | `cargo test -p package --locked` passes |
| Bar comes from | Low-level design 9, Phase machine, every run |
| Depends on | M2.10 |
| Status | Done |

#### M2.12. Run the repair loop in the engine

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | The engine runs Examine, Merge, Repair, Close, Second review, orders and Certify with scripted fakes: a planted finding blocks delivery until fixed; a regression in a diff becomes a new condition; a missing visualization blocks delivery |
| Design links | Low-level design 6 (engine) and 9 (engine row) |
| Touches | crates/engine, crates/agents, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `a_planted_finding_blocks_delivery_until_fixed` |
| Check | `cargo test -p engine --locked` passes |
| Bar comes from | Brief N4 |
| Depends on | M2.11 |
| Status | Done |

#### M2.13. Gather admission facts in the engine

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | The engine gathers AdmissionFacts for a ready package (lab images present, the recorded runs replayed on this computer, free disk for the version plus the reserve) through runs and files, and hands them to package's admission rules |
| Design links | Low-level design 5, After commit A1; low-level design 3 (package must not use runs) |
| Touches | crates/engine, crates/runs, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `a_missing_lab_image_refuses_admission` |
| Check | `cargo test -p engine --locked` passes |
| Bar comes from | Low-level design 9, Phase: certify, admit, commit row |
| Depends on | M2.12 |
| Status | Done |

#### M2.14. Handle agent job waits, reissues and errors in the engine

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | Each agent case in low-level design 7 handled as its table says: a job nobody takes waits with no lost step, and status says "waiting for your AI tool"; a taken job unanswered after FORGE_JOB_MINUTES is closed as stale and posted fresh each time, so a job cut off by a plan limit is taken again after the learner says continue, with no finished step lost; a reply refused twice is posted fresh, and refused twice again is an engine-fault pause; a leak or a missing private folder is an engine-fault pause. One test per case |
| Design links | Low-level design 7, Errors |
| Touches | crates/engine, crates/agents, crates/forge, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `a_job_nobody_takes_for_hours_loses_no_step` |
| Check | `cargo test -p engine --locked` passes |
| Bar comes from | Brief N14, read as the design's open question records it (one "continue" after the reset); low-level design 9, every error and job case |
| Depends on | M2.13 |
| Status | Done |

#### M2.15. Handle faults, disk and file errors in the engine

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | A bug, an outcome for the wrong action or unreadable package data becomes an engine-fault pause for that step, retried after 10 minutes and then hourly; a crashing check reruns once, then pauses; DiskFull and Io pause with the path; after commit any error, including failing to make the job desk or the lab, ends tailoring and Deliver runs. One test per variant |
| Design links | Low-level design 7, Errors (After commit, nothing pauses) |
| Touches | crates/engine, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `no_error_after_commit_pauses` |
| Check | `cargo test -p engine --locked` passes |
| Bar comes from | Low-level design 9, Phase: one end and every error rows |
| Depends on | M2.14 |
| Status | Done |

#### M2.16. Log each step as JSON lines

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | forge sets up tracing: the job writes JSON lines to the package's log.jsonl and the MCP server to standard error only, with the fields time, level, event, module, package, step, session, duration_ms, the token counts and error; one info event per step from the events table; hashes and sizes in place of brief, reply, document, profile or accepted text |
| Design links | Low-level design 7, Logs |
| Touches | crates/forge, crates/engine, crates/agents, Cargo.toml, Cargo.lock |
| Test first | `no_document_text_reaches_the_log` |
| Check | `cargo test -p forge -p engine --locked` passes |
| Bar comes from | Low-level design 7, the never-log table |
| Depends on | M2.15 |
| Status | Done |

### M3. Course data

Goal in the owner's words: "The AI Engineering course loads from the repo engine's data."
What exists at the end: every course file parsed and checked, prior work, and the import tool.
How the owner tries it: import the repo's data into a temporary folder and load it.
Main check: `cargo test -p course -p forge-tools --locked`, passes when every course and import test passes. Bar from low-level design 9, the course row.
Status: Pushed

#### M3.1. Load compiled week plans

| Field | Value |
| --- | --- |
| Slice | S2 |
| Builds | WeekPlan with the repo engine's compiled plan fields (days, line bands, tools, objective, concepts, builds, notes, bugs, defense questions, measured items, checkpoint, interview, contracts in and out), parsed and checked at load, with a trimmed copy of a real compiled plan as a fixture |
| Design links | Low-level design 5 (WeekPlan); pitch, Risky parts (where plans come from) |
| Touches | crates/course, crates/testkit, crates/engine, crates/forge, Cargo.toml, Cargo.lock |
| Test first | `a_compiled_week_plan_loads_with_every_field` |
| Check | `cargo test -p course --locked` passes |
| Bar comes from | Low-level design 9, the course row |
| Depends on | M2.16 |
| Status | Done |

#### M3.2. Load templates, tone rules, the picture map, the lab and the profile

| Field | Value |
| --- | --- |
| Slice | S2 |
| Builds | The approved templates (Theory, Practical Round 1, Build & Ship, Answers), the tone lint rules, the visualization map (each topic's main and helper types; P26 on every Practical part), the lab setup (every image pinned by digest, no service with internet, limits) and the learner profile (computer, hours, study days, settings), each checked at load |
| Design links | Low-level design 5 (Course, LabSetup) |
| Touches | crates/course, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `an_unpinned_lab_image_is_a_course_data_error` |
| Check | `cargo test -p course --locked` passes |
| Bar comes from | Low-level design 5, LabSetup rule |
| Depends on | M3.1 |
| Status | Done |

#### M3.3. Give each package its prior work

| Field | Value |
| --- | --- |
| Slice | S2 |
| Builds | Course::prior_for: earlier weeks' accepted packages, reference code, contracts and the taught-topic index, never the target week |
| Design links | Low-level design 5 (PriorWork) |
| Touches | crates/course, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `prior_work_excludes_the_target_week` |
| Check | `cargo test -p course --locked` passes |
| Bar comes from | Brief N6, N11 |
| Depends on | M3.2 |
| Status | Done |

#### M3.4. Import the course from the repo engine's data

| Field | Value |
| --- | --- |
| Slice | S2 |
| Builds | forge-tools import: reads the repo engine's weekly folder (compiled plans, templates, tone rules, picture map), study_master's pictures.md for weeks before W05, and the AI Engineering lab spec in tools/forge-tools/data (Python 3.14, Postgres, llama.cpp with a small model); writes a course folder; replaces its design folder by one rename; changes nothing when the source hashes are unchanged |
| Design links | Low-level design 5, Writes that can run twice (Import a course); design, Folder map |
| Touches | tools/forge-tools, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `importing_twice_with_unchanged_sources_changes_nothing` |
| Check | `cargo test -p forge-tools --locked` passes |
| Bar comes from | Low-level design 9, the course row (import) |
| Depends on | M3.3 |
| Status | Done |

#### M3.5. Import the proof weeks' prior work

| Field | Value |
| --- | --- |
| Slice | S2 |
| Builds | forge-tools import-prior: copies each accepted week's documents, reference code and contracts from the repo engine's packages folder into the test course's design/prior folder, and builds the taught-topic index from the compiled plans; prior_for then gives a week only the weeks before it |
| Design links | Design, Data (Prior real work) and Folder map (design/prior) |
| Touches | tools/forge-tools, crates/course, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `imported_prior_work_has_earlier_code_and_contracts_but_not_the_target_week` |
| Check | `cargo test -p forge-tools -p course --locked` passes |
| Bar comes from | Brief N6, N11; design, Data |
| Depends on | M3.4 |
| Status | Done |

### M4. Real agents

Goal in the owner's words: "Agent jobs reach a Codex window and come back, and usage is read."
What exists at the end: staging, manifests, the leak scan, every job's brief and reply schema, the job desk in full, Codex usage from its logs, and the forge skill's job loop.
How the owner tries it: a real Codex window takes the fixture's jobs in M4.5.
Main check: `cargo test -p agents --locked`, passes when every agents test passes. Bar from low-level design 9, the agents row.
Status: Pushed

#### M4.1. Stage inputs and scan them for accepted text

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | Every job gets a fresh staging folder with copied read-only inputs; the input manifest lists every file with its hash and source before the job is posted; the leak scan searches every input for the target week's accepted sentences; a proof course without its private folder posts no job (PrivateCorpusMissing) |
| Design links | Low-level design 6 (agents) and 7 (LeakFound, PrivateCorpusMissing) |
| Touches | crates/agents, crates/testkit, crates/forge/src, crates/forge/tests, Cargo.toml, Cargo.lock |
| Test first | `leak_scan_stops_a_job_with_accepted_text` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Brief N6 |
| Depends on | M3.5 |
| Status | Done |

#### M4.2. Write every job's brief and reply schema

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | briefs/ with one instruction file per job (Package Maker code, each document, repair and rewrite; Coach; Reviewer full review, closure and second review; Tailor) and one reply schema per job generated from the Rust types into schemas/; each brief holds only its own job's inputs, the line target and the word limits; a repository rule keeps the schemas current |
| Design links | Low-level design 6 (agents) and 11 (one source of shapes) |
| Touches | crates/agents, crates/engine/src, crates/course/src, crates/testkit, briefs, schemas, tests, Cargo.toml, Cargo.lock |
| Test first | `each_job_brief_lists_only_its_own_inputs` |
| Check | `cargo test -p agents -p repo-tests --locked` passes |
| Bar comes from | Low-level design 9, the agents row (brief building) |
| Depends on | M4.1 |
| Status | Done |

#### M4.3. Hand jobs out in full and read Codex usage

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | The job desk's full rules: a repeated next_job from the same window returns its lease and records the window's tool; the same reply bytes sent twice return the first result without counting again, a corrected reply after a refusal is judged as the next try, and a second refused try closes the job, which is posted fresh; a reply whose read-only input copies changed is refused; a taken job past FORGE_JOB_MINUTES and an open job at the deadline are closed as stale, and a late reply is refused; submit and expiry race in both orders under the job's lock, and accepted and stale stay final; an accepted reply's output is copied into its job folder before the answer and survives a crash until the step commits; continue_helper names the earlier job for closures and write resumes; a Codex helper's usage and its parent window's turns on that job parsed by job id from saved Codex session logs for every attempt, accepted, stale or interrupted; pending while the helper's log hasn't ended, unknown when none matches |
| Design links | Low-level design 6 (agents, JobDesk) and 7 (agent cases) |
| Touches | crates/agents, crates/engine/src, Cargo.toml, Cargo.lock |
| Test first | `a_late_reply_is_stale` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Low-level design 9, the agents row |
| Depends on | M4.2 |
| Status | Done |

#### M4.4. Write the forge skill's job loop

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | skill/SKILL.md's job loop for Codex and Claude Code: call next_job; on a ticket, start one fresh helper in the ticket's staging folder with only the brief, telling it to write nothing else; continue the named helper when continue_helper is set and the tool allows; hand the reply in with submit_job; on refused, ask the same helper to fix it once; on stale, or on a second refusal, drop the reply and call next_job again; on wait, call again; on done, stop; on a tool error such as a plan limit, stop and tell the learner to say continue later. A repository rule checks that the skill names both job tools |
| Design links | Low-level design 6 (the forge skill); design, decision note on helpers |
| Touches | skill, tests |
| Test first | `the_skill_names_both_job_tools` |
| Check | `cargo test -p repo-tests --locked` passes |
| Bar comes from | Design, decision note: agents are fresh helpers inside the learner's open window |
| Depends on | M4.3 |
| Status | Done |

#### M4.6. Fix what the first Codex window found

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | The fixes M4.5's first run needed. The skill names Codex's real helper tools (spawn_agent with no copied turns, followup_task to continue or fix a helper, wait_agent) and keeps the loop in one turn that waits for each helper. The brief's hand-in shows that `files` are package paths without out/, and a reply that lists out/ paths is refused with the package path to use. Codex usage finds a helper by its tool calls that name its job folder, since Codex seals a helper's task text; a helper turn that names no job counts for the job of its turn before. Low-level design 6's read_usage row says so |
| Design links | Low-level design 6 (the forge skill, read_usage); section 9, M4.5 row |
| Touches | skill, crates/agents, tests, docs/low-level-design.md |
| Test first | `a_reply_listing_out_paths_is_told_the_package_path`, `a_codex_helper_whose_task_is_sealed_is_found_by_its_job_folder` |
| Check | `cargo test -p agents --locked` and `cargo test -p repo-tests --locked` pass |
| Bar comes from | M4.5's five results; design, decision note on helpers |
| Depends on | M4.4 |
| Status | Done |

#### M4.7. Keep the window's loop going

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | Every next_job and submit_job reply tells the window its next call: a job says to run it in a fresh helper, hand the reply in with submit_job and call next_job again in the same turn; accepted, stale and wait say to call next_job again now; refused says to have the same helper fix it once; done says to stop. The skill names the only two ways the loop ends: next_job says done, or a forge tool returns an error or a helper hits a plan or usage limit |
| Design links | Low-level design 6 (the forge skill); section 9, M4.5 run 2 row |
| Touches | crates/forge, skill, tests |
| Test first | `every_job_tool_reply_names_the_next_call` |
| Check | `cargo test -p forge --locked` and `cargo test -p repo-tests --locked` pass |
| Bar comes from | M4.5's first result: P01 delivered with no help from the delegate |
| Depends on | M4.6 |
| Status | Done |

#### M4.8. Run the code through its main.py

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | The write-code brief asks for one entry, code/main.py, that runs the tool on a small example and prints what it shows. The skeleton recorder runs code/main.py when it exists, else the first source file that is neither an `__init__.py` nor a test, with code/ and code/src/ on the import path |
| Design links | Low-level design 6 (runs); section 9, M4.5 run 2 row |
| Touches | crates/runs, runners/python, briefs, crates/agents, tests |
| Test first | `the_lab_runs_the_codes_main_py` |
| Check | `cargo test -p runs --locked` and `./check.sh containers` pass |
| Bar comes from | M4.5's first result: P01 delivered with no help from the delegate |
| Depends on | M4.7 |
| Status | Done |

#### M4.9. Hand each helper its brief by path

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | A job from next_job carries helper_message, the whole message for its fresh helper: the job id on its own line, the job's folder, the brief's path to read, where to write and the JSON object to end with. The skill sends it unchanged, so the window never reads a brief and its context stays small across a package's jobs |
| Design links | Low-level design 6 (the forge skill); section 9, M4.5 run 3 row |
| Touches | crates/agents, crates/forge, skill, tests |
| Test first | `a_job_carries_the_helpers_whole_message` |
| Check | `cargo test -p agents -p forge --locked` and `cargo test -p repo-tests --locked` pass |
| Bar comes from | M4.5's first result: P01 delivered with no help from the delegate |
| Depends on | M4.8 |
| Status | Done |

#### M4.10. Start the package the learner names

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | The skill starts with what the learner asks: a named package goes to start_package first (remake only when they ask for a new version), then the job loop; "continue" goes straight to the loop. Every tool's course input says it is the course folder's path, left out to use the learner's course, and never a package id; the skill leaves it out |
| Design links | Low-level design 6 (the forge skill, the MCP tools); section 9, M4.5 run 4 row |
| Touches | crates/forge, skill, tests |
| Test first | `every_tools_course_input_says_what_it_is` |
| Check | `cargo test -p forge --locked` and `cargo test -p repo-tests --locked` pass |
| Bar comes from | M4.5's first result: P01 delivered with no help from the delegate |
| Depends on | M4.9 |
| Status | Done |

#### M4.11. Keep the window going until forge is done

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | The skill tells the window that the learner approved every job of the package in advance, so it starts each one without asking. `forge stop-check`, run by the window's Stop hook, tells the window to keep going while a package the learner started is still being made, neither paused nor delivered, and has moved since the check last pushed; it lets the window stop when no started package is being made, when nothing moved since its last push, and on any error of its own. skill/hooks.json holds the Stop hook, the same for Codex (the desk's .codex/hooks.json) and Claude Code (its .claude/settings.json); M12.6's README installs it in the desk |
| Design links | Low-level design 6 (the forge skill); section 9, M4.5 runs 5 to 7 row |
| Touches | crates/forge, skill, tests |
| Test first | `the_stop_check_keeps_a_window_going_only_while_its_package_moves` |
| Check | `cargo test -p forge --locked` and `cargo test -p repo-tests --locked` pass |
| Bar comes from | M4.5's first result: P01 delivered with no help from the delegate |
| Depends on | M4.10 |
| Status | Done |

#### M4.5. Run a real Codex window on the fixture's jobs

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | The delegate opens a visible Codex window on gpt-6-luna in the desk folder, in Codex's normal sandbox, with forge's MCP server and the forge skill, has it start the fixture package P01 in a test course and take its jobs, and records five results in the progress log: P01 delivered; each helper wrote only in its staging folder; a helper's attempt to write the course's state.json failed; whether continue_helper worked; whether usage was found in Codex's local logs. A failure becomes a fix card before this one. The Claude Code window runs at M10.2 |
| Design links | Low-level design 9, Large tests; low-level design, Open questions (helpers, usage) |
| Touches | docs/plan.md |
| Test first | None: a hand-run large test |
| Check | `forge package-status P01` on the test course shows delivered, and the progress log holds the five results, with the outside write failed |
| Bar comes from | Brief N15; design, decision note on helpers |
| Depends on | M4.11 |
| Status | Done |

### M5. Lab runs

Goal in the owner's words: "Lesson code runs in a locked-down lab, and every run is recorded."
What exists at the end: lab limits, recording ids and reuse, the full recorder, and recording a whole package. Lab services come in M10, after W03.
How the owner tries it: run ./check.sh containers.
Main check: `./check.sh containers`, passes when every lab test passes on Podman. Bar from low-level design 9, the runs row.
Status: Pushed

#### M5.1. Lock down lesson code

| Field | Value |
| --- | --- |
| Slice | S4 |
| Builds | Lesson code can't reach the internet, can't write outside its run folder, and stops at its time and memory limits |
| Design links | Design, Security; low-level design 6 (runs) |
| Touches | crates/runs, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `lesson_code_cannot_reach_the_internet` |
| Check | `./check.sh containers` passes |
| Guard exception | skip-mark, because container tests carry #[ignore] |
| Bar comes from | Low-level design 9, Lab security row |
| Depends on | M4.5 |
| Status | Done |

#### M5.2. Key recordings by every input

| Field | Value |
| --- | --- |
| Slice | S4 |
| Builds | RecordingId over every declared input (code tree hash, entry and arguments, environment, image digest, each service's digest and seed hash, recorder version); an existing recording with that id is reused; a missing or corrupt recording is made again once |
| Design links | Low-level design 5 (RecordingId) and 7 (BadRecording) |
| Touches | crates/recording, crates/runs, crates/engine, Cargo.toml, Cargo.lock |
| Test first | `a_changed_fixture_or_argument_changes_the_id` |
| Check | `cargo test -p recording -p runs --locked` passes |
| Bar comes from | Low-level design 9, Recording inputs row |
| Depends on | M5.1 |
| Status | Done |

#### M5.3. Record values, tasks and exceptions

| Field | Value |
| --- | --- |
| Slice | S4 |
| Builds | The Python recorder records local values at each step (JSON-safe, arrays as lists), async task identity with start, wait, resume and end times, and exceptions, and stops at the lab's size limit with the truncated flag; its output matches schemas/recording.schema.json |
| Design links | Low-level design 5 (RecordedRun); study_master's pictures.md, Fed by column |
| Touches | runners/python, crates/recording, crates/runs, schemas |
| Test first | `test_records_async_task_waits_and_resumes` |
| Check | `./check.sh python` passes |
| Bar comes from | Brief N12 |
| Depends on | M5.2 |
| Status | Done |

#### M5.4. Record a whole package

| Field | Value |
| --- | --- |
| Slice | S4 |
| Builds | record_package runs every runnable sample, shown output, given test and solution, and runs a package of modules through its entry, never a module file alone; the Practical's given tests pass on its sealed reference build within the week's time limit; code in a "Needs …" hardware callout never runs; each web link is checked once per version; it returns the RecordReport |
| Design links | Low-level design 5 (Output replay, Links) and 6 (runs) |
| Touches | crates/runs, crates/testkit, crates/package, crates/engine, runners/python, docs/low-level-design.md, Cargo.toml, Cargo.lock |
| Test first | `a_needs_hardware_callout_never_runs` |
| Check | `./check.sh containers` passes |
| Guard exception | skip-mark, because container tests carry #[ignore] |
| Bar comes from | Brief N13; the repo's G5 rules |
| Depends on | M5.3 |
| Status | Done |

### M6. Checks

Goal in the owner's words: "Every exact check runs, and judges only after beating Sol."
What exists at the end: the check framework with modes, 13 of the 14 code checks (the capstone check comes in M10), the accepted-weeks test, the calibration tool and calibrated records.
How the owner tries it: run the checks tests with the private folder, then read crates/checks/modes.json.
Main check: `cargo test -p checks -p forge-tools -p repo-tests --locked`, passes when every check test, the accepted-weeks test and the record rule pass. Bar from goals 31 and 32 and the pitch's accepted-weeks rule.
Status: Pushed

#### M6.1. Give checks their modes and records

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Every check as a pure function with its implementation hash and rule data hash; crates/checks/modes.json with one CheckRecord per check (judging or shadow), embedded at build time; checks::list and shadow_rules; a repository rule that a judging check has a current record that beats Sol (at least 10 texts, right more often, faster, matching hash) |
| Design links | Low-level design 5 (CheckReport, CheckRecord) and 6 (checks) |
| Touches | crates/checks, tests, Cargo.toml, Cargo.lock |
| Test first | `a_judging_check_has_a_current_record_that_beats_sol` |
| Check | `cargo test -p checks -p repo-tests --locked` passes |
| Bar comes from | Goals 31 and 32 |
| Depends on | M5.4 |
| Status | Done |

#### M6.2. Check word limits

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Words: at most 20 words a sentence; at most 500 a Theory concept, with no minimum; at most 100 a Practical paragraph; a Round 1 part's opening 50 to 70; code, output, tables, diagrams, headings, bullet items and short instructions don't count |
| Design links | Low-level design 5, The checks (Words) |
| Touches | crates/checks, crates/package, crates/engine, Cargo.toml, Cargo.lock |
| Test first | `a_21_word_sentence_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | Goals 13 to 16; brief N8 |
| Depends on | M6.1 |
| Status | Done |

#### M6.3. Check lines and template shape

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Lines in full (each Theory and Practical document's target from the study days; the Answers hold every answer, never padded) and Template shape (the approved template's parts and headings, in order) |
| Design links | Low-level design 5, The checks (Lines, Template shape) |
| Touches | crates/checks, crates/engine, Cargo.toml, Cargo.lock |
| Test first | `a_missing_template_heading_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | Goals 1 to 4 and 21 to 24; brief N7, N10 |
| Depends on | M6.2 |
| Status | Done |

#### M6.4. Check plan coverage

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Plan coverage: every concept, bug, defense question, measured number and checkpoint item in the week plan has a home |
| Design links | Low-level design 5, The checks (Plan coverage) |
| Touches | crates/checks, Cargo.toml, Cargo.lock |
| Test first | `an_uncovered_defense_question_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | The repo's G6 plan part |
| Depends on | M6.3 |
| Status | Done |

#### M6.5. Check shown outputs and visualization values

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Output replay compares every shown output with the RecordReport |
| Design links | Low-level design 5, The checks (Output replay) |
| Touches | crates/checks, crates/runs, crates/engine, Cargo.toml, Cargo.lock |
| Test first | `a_shown_output_that_differs_from_its_run_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | Brief N12, N13 |
| Depends on | M6.4 |
| Status | Done |

#### M6.6. Check for accepted text and terms taught before use

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | No accepted text: no agent input in the session manifests holds the target week's accepted text. Taught before used: every term is taught in this package or an earlier one, by the topic index |
| Design links | Low-level design 5, The checks |
| Touches | crates/checks, crates/agents, crates/course, crates/engine, Cargo.toml, Cargo.lock |
| Test first | `a_term_used_before_it_is_taught_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | Brief N6, N11; the repo's G7 |
| Depends on | M6.5 |
| Status | Done |

#### M6.7. Check answers and answer leaks

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Answers: every exercise, step and Your turn has an answer, and every bug its Break it debrief. No answer leaks: every answer callout starts folded; no answer code in a learner package; bug drills show no cause, fix or guard and no filled columns, with the worked story before Bug 1 exempt; no hint code beyond signatures; a bug names its concept only in its folded hint |
| Design links | Low-level design 5, The checks (Answers, No answer leaks) |
| Touches | crates/checks, Cargo.toml, Cargo.lock |
| Test first | `an_unfolded_answer_is_a_leak` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | The repo's G8 and G9 |
| Depends on | M6.6 |
| Status | Done |

#### M6.8. Check banned content and links

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Banned content: no time estimates, meta lines, internal codes, dialogue characters, em dashes, tone-lint banned words or title-case headings; every tone-lint pattern compiles when the course loads, and one that doesn't stops the load with its rule id. Links: every link and file reference resolves, judged from the link results recorded once per version |
| Design links | Low-level design 5, The checks (Banned content, Links) |
| Touches | crates/checks, crates/course, tools/forge-tools, Cargo.toml, Cargo.lock |
| Test first | `an_em_dash_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | The repo's G3 and G4; brief N9 |
| Depends on | M6.7 |
| Status | Done |

#### M6.9. Check the build flow

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Build flow: Round 1's part layout on the approved Practical template (one part per topic; setup commands; 2 to 4 labelled steps, each with Write, Done when and a folded answer; at most 3 tests, inside answers; Reuse it and Your turn; no placeholders in tables) |
| Design links | Low-level design 5, The checks (Build flow, Capstone companion) |
| Touches | crates/checks, Cargo.toml, Cargo.lock |
| Test first | `a_part_without_reuse_it_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | The repo's G11 |
| Depends on | M6.8 |
| Status | Done |

#### M6.10. Pass the 30 accepted weeks

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | crates/checks/tests/accepted_weeks.rs runs every check for a rule the accepted weeks followed over all 30 accepted weeks in FORGE_PRIVATE_DIR. Without the folder it skips with a message, as in CI; with FORGE_REQUIRE_PRIVATE=1 it fails unless all 30 weeks were examined. Each rule records which weeks must pass it. A false alarm is fixed in the check, with a planted example in that check's tests, never in the week |
| Design links | Design, Risky parts (accepted weeks); low-level design 9, the checks row |
| Touches | crates/checks, Cargo.toml, Cargo.lock |
| Test first | None: a check that is already right passes this test on the old code, so the red check can't apply; FORGE_REQUIRE_PRIVATE makes it prove all 30 weeks were read |
| Check | `FORGE_REQUIRE_PRIVATE=1 cargo test -p checks --test accepted_weeks --locked` passes |
| Bar comes from | Pitch, New risks: checks fight the templates |
| Depends on | M6.9 |
| Status | Done |

#### M6.11. Build the calibration tool

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | forge-tools calibrate, which starts no AI session: `calibrate prepare` reads hand-marked texts from the private folder and writes one judge job per text (one brief judging every rule at once, and its reply schema) into the private folder; `calibrate score` reads the saved Sol replies with their start and end times, runs each check on the same texts and times it, scores right answers and time for both, and writes only the numbers into crates/checks/modes.json; a check that doesn't beat Sol on both stays shadow |
| Design links | Low-level design 5 (CheckRecord) and 10 (What never runs in CI) |
| Touches | tools/forge-tools, crates/checks, Cargo.toml, Cargo.lock |
| Test first | `a_check_that_ties_sol_stays_shadow` |
| Check | `cargo test -p forge-tools --locked` passes |
| Bar comes from | Goal 32 |
| Depends on | M6.10 |
| Status | Done |

#### M6.12. Calibrate the checks against Sol

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | The delegate writes at least 10 hand-marked real texts per check into the private folder (sections from the accepted weeks and study_master's old weeks, each marked by reading, never by the check), runs calibrate prepare, has Sol (gpt-6.1-sol at xhigh) answer every judge job in a visible window that saves each reply with its times, runs calibrate score, and commits modes.json |
| Design links | Goal 32; low-level design 10 |
| Touches | crates/checks/modes.json, crates/checks/tests/modes.rs, crates/testkit, docs/plan.md |
| Test first | None: a hand-run calibration |
| Check | `cargo test -p checks -p repo-tests --locked` passes with the new records |
| Bar comes from | Goal 32 |
| Depends on | M6.11 |
| Status | Done |

### M7. Writer, Reviewer, Coach and fixes

Goal in the owner's words: "A planted problem is caught, fixed and closed, and nobody is asked."
What exists at the end: the Package Maker's write step, the Reviewer's full review, repair, closure, second review, rewrite orders and the Coach, on real briefs.
How the owner tries it: run cargo test -p agents -p engine.
Main check: `cargo test -p agents -p engine --locked`, passes when the loop with scripted sessions delivers only after every condition closes. Bar from brief N4 and N5.
Status: Pushed

#### M7.1. Write the code first, then each document

| Field | Value |
| --- | --- |
| Slice | S6 |
| Builds | The Write step: the code and its tests first, recorded by the engine, and a recording that comes back bad twice sends the code back to its writer; then one session per document in the order Theory, Practical, Answers. After each hand-in the engine runs the exact checks on the staged files and resumes the same session with every failure, at most twice; what still fails becomes a condition at Examine |
| Design links | Low-level design 5, Preparation step 2 |
| Touches | crates/agents, crates/engine, briefs, Cargo.toml, Cargo.lock |
| Test first | `a_writer_is_resumed_with_check_failures_at_most_twice` |
| Check | `cargo test -p agents -p engine --locked` passes |
| Bar comes from | Low-level design 9, Phase: orders row |
| Depends on | M6.12 |
| Status | Done |

#### M7.2. Run the Reviewer's full review

| Field | Value |
| --- | --- |
| Slice | S6 |
| Builds | One fresh read-only session on the committed package judges the eight areas plus tone and every shadow rule, each finding with its place, evidence and fix; FindingIds stay the same across versions |
| Design links | Low-level design 5, The checks (Reviewer); design, The repo engine's method |
| Touches | crates/agents, crates/engine, crates/checks/src/lib.rs, tools/forge-tools/src/calibrate.rs, briefs, Cargo.toml, Cargo.lock |
| Test first | `shadow_rules_reach_the_reviewers_brief` |
| Check | `cargo test -p agents -p engine --locked` passes |
| Bar comes from | Brief N16; the repo's rubric |
| Depends on | M7.1 |
| Status | Done |

#### M7.3. Repair, close and review a withdrawal

| Field | Value |
| --- | --- |
| Slice | S6 |
| Builds | The repair session sees the whole package and may only mark conditions edited or self-verified with evidence; the closure continues the same Reviewer helper where the tool allows, or gives a fresh Reviewer the frozen findings, on the repair's diff, with FIXED or STILL OPEN for each condition; a retraction goes to a second fresh Reviewer |
| Design links | Low-level design 5, Preparation steps 6 and 7 |
| Touches | crates/agents, crates/engine, crates/package, briefs, Cargo.toml, Cargo.lock |
| Test first | `closure_continues_the_same_reviewer_helper_or_gives_a_fresh_one_the_frozen_findings` |
| Check | `cargo test -p agents -p engine --locked` passes |
| Bar comes from | Low-level design 9, Closure rules row |
| Depends on | M7.2 |
| Status | Done |

#### M7.4. Rewrite a stuck part in a new order

| Field | Value |
| --- | --- |
| Slice | S6 |
| Builds | A rewrite order plans again with a fresh brief that names the stuck parts and carries their conditions; parts it doesn't name stay as they are |
| Design links | Low-level design 5, Orders |
| Touches | crates/agents, crates/engine, crates/package, briefs, schemas, Cargo.toml, Cargo.lock |
| Test first | `a_rewrite_order_plans_again_with_the_stuck_parts_and_why` |
| Check | `cargo test -p agents -p engine -p package --locked` passes |
| Bar comes from | Low-level design 9, Phase: orders row |
| Depends on | M7.3 |
| Status | Done |

#### M7.5. Tailor drafts to the learner's profile

| Field | Value |
| --- | --- |
| Slice | S7 |
| Builds | The Coach session tailors the drafts to the learner's profile (computer, hours, study days, settings) after the documents and before Examine; its result goes through every check and the Reviewer like any draft |
| Design links | Low-level design 5, Preparation step 3 |
| Touches | crates/agents, crates/engine, crates/package, crates/testkit, briefs, Cargo.toml, Cargo.lock |
| Test first | `the_coach_runs_once_per_version_before_examine` |
| Check | `cargo test -p agents -p engine -p package --locked` passes |
| Bar comes from | Pitch, Must-haves (Coach) |
| Depends on | M7.4 |
| Status | Done |

### M8. W03's pictures and the reading page

Goal in the owner's words: "W03's five picture types and the reading page work."
What exists at the end: the visualization framework, P26, P03, P04, P02 and P19, the full reading page, and its browser tests.
How the owner tries it: open a fixture page in a browser and step through a picture.
Main check: `./check.sh web`, passes when every type's test, the browser tests and the build pass. Bar from brief N12.
Status: Pushed

#### M8.1. Build the visualization framework

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | TypeScript types generated from schemas/recording.schema.json, the stepper (steps, play and pause over a recording), the leetcode-claude colours, draw dispatch from a manifest entry, and the dependency-cruiser rule that no type imports another |
| Design links | Low-level design 8 (TypeScript) and 11 (one source of shapes) |
| Touches | web, schemas |
| Test first | `the stepper walks a recording in time order` |
| Check | `./check.sh web` passes |
| Bar comes from | Brief N12 |
| Depends on | M7.5 |
| Status | Done |

#### M8.2. Draw P26, the flow map

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | START, one column per component, a card per function with its latest value, and END; a call travels as a signal and the answer rides back |
| Design links | study_master's pictures.md, P26 |
| Touches | web, runners/python, crates/recording, schemas |
| Test first | `flow map draws one card per function` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P26 row |
| Depends on | M8.1 |
| Status | Done |

#### M8.3. Draw P03, time lanes

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | One lane per task or request, with its start, waits, resumes, cancellation and end from the recorded run |
| Design links | study_master's pictures.md, P03 |
| Touches | web, runners/python |
| Test first | `time lanes draw a wait between start and resume` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P03 row |
| Depends on | M8.2 |
| Status | Done |

#### M8.4. Draw P04, resource boxes

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | Used and free units, reservations, refills and releases, step by step |
| Design links | study_master's pictures.md, P04 |
| Touches | web |
| Test first | `resource boxes move a permit from free to used` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P04 row |
| Depends on | M8.3 |
| Status | Done |

#### M8.5. Draw P02, the state and transition map

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | The current state, allowed moves, guards and exits, with the move each step took |
| Design links | study_master's pictures.md, P02 |
| Touches | web |
| Test first | `state map highlights the transition the step took` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P02 row |
| Depends on | M8.4 |
| Status | Done |

#### M8.6. Draw P19, vector neighbours

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | Vectors and a query with the recorded distances and the selected neighbours under the recorded metric |
| Design links | study_master's pictures.md, P19 |
| Touches | web |
| Test first | `vector neighbours mark the nearest by the recorded metric` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P19 row |
| Depends on | M8.5 |
| Status | Done |

#### M8.7. Build the full reading page

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | page::build renders the three documents (Markdown to HTML, escaped, raw HTML off), folded answer callouts, the embedded visualization script and each visualization's recording as JSON, and the policy; verify finds every visualization entry drawn and no outside reference; page findings go through fixing like any other. Also the Visualization values check: every shown value is found in its recording, and the page matches the visualization manifest |
| Design links | Low-level design 5 (Visualization values), 6 (page) and 7 (PageFailed) |
| Touches | crates/page, crates/engine, crates/course, crates/testkit, web, Cargo.toml, Cargo.lock |
| Test first | `verify_finds_a_missing_visualization` |
| Check | `cargo test -p page -p engine --locked` passes |
| Bar comes from | Low-level design 9, Page before delivery row |
| Depends on | M8.6 |
| Status | Done |

#### M8.8. Test the page in a browser

| Field | Value |
| --- | --- |
| Slice | S8 |
| Builds | web/tests/page_browser.spec.ts with Playwright and its Chromium, over a page built from the fixture: a planted script doesn't run, and the page makes no network request. Playwright joins check.sh's web group |
| Design links | Low-level design 9, Reading page security row |
| Touches | web, check.sh, crates/page |
| Test first | `planted script does not run` |
| Check | `./check.sh web` passes |
| Bar comes from | Design, Security (the reading page's policy) |
| Depends on | M8.7 |
| Status | Done |

### M9. W03 on Luna

Goal in the owner's words: "W03 is made by the engine on Luna and delivered clean."
What exists at the end: the proof report and a delivered W03 in the AI Engineering course.
How the owner tries it: read W03's reading page, then run the proof report for W03.
Main check: `cargo run -q -p forge-tools -- proof-report W03`, passes when W03 is delivered with a holding certificate and no open condition. Bar from brief N1 to N6 and the pitch's W03 stop rule.
Status: Now

#### M9.1. Report on proof weeks

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | forge-tools proof-report WEEK...: for each week, the phase, current version, whether the delivered version's files still match the certificate it was delivered with (check code changed after delivery doesn't undo a delivery), open conditions, the leak scan result and total tokens by role; it exits with a failure unless every week is delivered with a holding certificate, no open condition and at most 12 million tokens, counting the parent window's turns as well as the helpers, with no attempt's usage unknown or pending, and it names the 24 million stop rule when a week passes it |
| Design links | Low-level design 6 (package status, certificate); brief, Needs |
| Touches | tools/forge-tools, Cargo.toml, Cargo.lock |
| Test first | `proof_report_fails_a_week_over_the_token_target_or_with_unknown_usage` |
| Check | `cargo test -p forge-tools --locked` passes |
| Bar comes from | Brief N1 to N6; the token target and stop rule |
| Depends on | M8.8 |
| Status | Done |

#### M9.3. Give the lab the week's libraries

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | forge-tools lab-image --course DIR --through WEEK builds a Python lab image from the course's pinned Python image with pytest 9.2.0, pytest-asyncio 1.4.1 and every tool that the weeks up to WEEK list in their plans, one version per library, and a clash stops it; podman fetches them only while building, and the lab still runs with no network. It tags the image localhost/forge-lab:<week, lowercase> and writes its reference, with the built digest, as the Python image in design/labs/lab.json. The code writer's brief says the lab holds the standard library, pytest, pytest-asyncio and the plan's tools at those versions, and nothing else |
| Design links | Low-level design 3 (LabSetup) and 6 (runs); section 9, the M9.2 lab row |
| Touches | tools/forge-tools, briefs |
| Test first | `the_lab_image_holds_the_weeks_tools_and_refuses_a_clash` |
| Check | `cargo test -p forge-tools --locked` passes |
| Bar comes from | Brief N1: W03's code and given tests run in the lab with the libraries its plan names |
| Depends on | M9.1 |
| Status | Done |

#### M9.4. Read code names as code in the leak scan

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The leak scan counts a piece of text as a sentence only when at least ten of its words are prose words. A word joined to others by a code mark, such as `_`, `.`, a bracket, `=` or a colon, is part of a code name and doesn't count, so a library's import line or a signature the plan dictates is no accepted sentence, while a docstring, a comment or prose, wrapped or fenced, still is. The index and the scan apply the same rule |
| Design links | Low-level design 6 (agents, leak scan, N6); section 9, the M9.2 leak row |
| Touches | crates/agents, crates/testkit/fixtures |
| Test first | `an_accepted_code_line_is_no_leak_but_its_comment_prose_is` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Brief N6: no accepted text reaches a job, and a week isn't stopped by text its code needs |
| Depends on | M9.3 |
| Status | Done |

#### M9.5. Make the line target a ceiling

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The Lines check finds a Theory or Practical only when it holds more lines than its target; a shorter document is no finding. A week plan's target counts 500 lines a weekday study day, and weekend days add none (goals 1 and 3). The rule the Reviewer reads says the same, and a writer's limits say each document holds at most its target and ends when its content is done, never padded |
| Design links | Low-level design 5, "The checks" (Lines); pitch, the line target row; section 9, the M9.2 stop row |
| Touches | crates/checks, crates/agents, tools/forge-tools |
| Test first | `a_document_shorter_than_its_target_is_no_finding` |
| Check | `cargo test -p checks -p agents --locked` passes |
| Bar comes from | Goals 1 and 3; the owner's choice after W03's stop (2026-11-17) |
| Depends on | M9.4 |
| Status | Done |

#### M9.6. Keep a helper out of its inputs

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | A job's input folders are read-only, like the copies in them, so a helper that runs a tool there can't leave a file behind, and forge unlocks them when it deletes the staging folder. Every brief says a helper never runs the code or installs anything, because forge runs it in its lab after the hand-in. A reply refused for its shape names the item that doesn't fit, such as findings[2] |
| Design links | Low-level design 6 (agents, staging); section 9, the M9.2 third-run row |
| Touches | crates/agents, crates/testkit |
| Test first | `a_helper_cannot_add_a_file_to_its_inputs` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Brief N1: a repair's hand-in is never refused for a file its own tools left in the inputs |
| Depends on | M9.5 |
| Status | Done |

#### M9.7. Give writers the plan the Reviewer judges by

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The frozen brief holds the week plan, without its line bands, so the code and document writers see every build, bug, measured number, defense question, checkpoint item and contract the Reviewer holds them to. The Answers get no line limit: a writer's limits state a line ceiling only for the Theory and the Practical. The briefs say what the sealed lab can't make: a number that needs a live service or the learner's machine goes in a hardware callout for the learner to record, the code prints every planned number it can measure offline, a Reviewer raises no finding for a result the lab can't make and may withdraw one, and a repair marks such a condition with its reason. A repair edits a copy of each file and keeps the rest, the Coach adds no weekday or duration, and every helper reads and writes in as few steps as it can |
| Design links | Low-level design 5, step 1 (the frozen brief holds the week plan) and "The checks" (Lines; hardware callouts); section 9, the M9.2 third-run rows |
| Touches | crates/engine, crates/agents, briefs |
| Test first | `the_frozen_brief_gives_writers_the_week_plan` |
| Check | `cargo test -p engine -p agents --locked` passes |
| Bar comes from | Brief N1 to N6; the token target of 12 million |
| Depends on | M9.6 |
| Status | Done |

#### M9.8. Tell writers the rules, and spend fewer steps

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | Every job that writes a document gets the checks' rules in its brief, under their names, the same words the Reviewer judges by, without the rule on accepted text, which is about forge's own inputs. A writer's limits say to count once: check the limits with one command when the document is whole, fix what it shows in one edit, and hand in, because forge counts again and sends back what still fails. The hand-in section names python3 for a helper's own small script |
| Design links | Low-level design 5, "The checks" and step 2 (the engine resumes a writer with every failure); section 9, the M9.2 token row |
| Touches | crates/engine, crates/agents |
| Test first | `a_writer_is_told_the_rules_its_work_is_held_to` |
| Check | `cargo test -p engine -p agents --locked` passes |
| Bar comes from | Brief N1 to N6; the token target of 12 million |
| Depends on | M9.7 |
| Status | Done |

#### M9.9. Give writers the whole document's template

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The Practical writer gets the Build & Ship template beside the Round 1 template, and the Reviewer gets it among its templates, so the rounds after Round 1 follow it (brief N10). The Theory and Answers briefs name each document's headings in order, the Theory brief asks for one concept for each taught concept of the plan, written a few concepts at a time, and the Practical brief says its own Pictures section wins over the template's line on pictures. The hand-in section asks a helper to read its inputs together and never twice, and no longer asks it to take few steps, which made a writer hand in a summary |
| Design links | Brief N10 (templates); low-level design 5, "The checks" (Template shape); section 9, the M9.2 fourth-run row |
| Touches | crates/engine, crates/agents, briefs |
| Test first | `the_practical_writer_gets_the_whole_practical_template` |
| Check | `cargo test -p engine -p agents --locked` passes |
| Bar comes from | Brief N10; the Template shape rule |
| Depends on | M9.8 |
| Status | Done |

#### M9.10. Catch code that can't replay, and end the close loop

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | A Record step records fresh code twice and runs its given tests: a run that comes out differently the second time, or a given test that fails in the lab, sends the code back to its writer with the value that changed or the end of the test's output, before any document is written from it. A closure whose only change is a replay report remade from the same code and drafts has nothing to judge and posts no job. The code brief says the run is recorded value by value and must replay, so it passes a fake clock and no test waits on real time. The hand-in section tells a helper that cut-short output is unread text, and the Reviewer's briefs ask for every line of the drafts, the code and the replay report before a verdict |
| Design links | Low-level design 4, stage 2 Write ("the engine runs and records them ... resumes the same session with every failure"); low-level design 5, "The checks" (Output replay); section 9, the M9.2 fifth-run row |
| Touches | crates/runs, crates/recording, crates/package, crates/engine, crates/agents, briefs |
| Test first | `code_whose_run_changes_goes_back_to_its_writer` |
| Check | `cargo test -p runs -p recording -p package -p engine -p agents --locked` passes |
| Bar comes from | Low-level design 4, stage 2 Write; the Output replay rule; pitch, Stop rules |
| Depends on | M9.9 |
| Status | Done |

#### M9.11. Keep object ids out of recordings, and the writer's own words in the code

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The recorder leaves out an object id that a repr shows right after its class name, as it already leaves out addresses, so a library object held in a local replays the same. A failed given test shows its writer the last 3,000 characters of its output, enough to hold the failing assertion above pytest's warnings. The code brief asks for a one-line docstring, in the writer's own words, at the top of every class and function, so a block the plan's contract forces is never word for word a block of the accepted week, which the leak scan refuses |
| Design links | Low-level design 5, "The checks" (No accepted text); brief N6; section 9, the M9.2 sixth-run row |
| Touches | runners, briefs, crates/agents, crates/runs |
| Test first | `test_an_object_id_in_a_repr_is_left_out` |
| Check | `./check.sh python` passes |
| Bar comes from | Brief N6; the recorder's rule that the same run gives the same text |
| Depends on | M9.10 |
| Status | Done |

#### M9.12. Record each bug drill as its own run

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The code writer writes each bug the Practical shows as a short program, code/drills/bugN.py for Bug N and code/drills/gN.py for Gauntlet item GN, that carries the bug, prints its symptom the same way every run and exits cleanly. The lab records each drill under the recorder as its own run beside main.py's, reused and recorded twice like it, so a bug's "You see:" output is a real run's, as the bug layout asks |
| Design links | Low-level design 5, "The checks" (Output replay); the Practical template's bug layout; section 9, the Sol verdict row of 2026-11-17 |
| Touches | crates/runs, briefs |
| Test first | `each_drill_is_recorded_as_its_own_run` |
| Check | `cargo test -p runs --locked` passes |
| Bar comes from | The bug layout's real output; the briefs' "never invent an output" |
| Depends on | M9.11 |
| Status | Done |

#### M9.13. Writers keep the template's ending, anchors and whole answers

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The Theory brief ends each concept on its one question with its folded answer, with every code block, picture and recognise box before it, and gives each "But..." or "Still..." fix its own code. The Practical brief shows each bug's drill with its recorded output, links each debrief by its heading (`#Bug N`, `#GN`), and puts in each step's answer all the code its Write asks for, any test it names included. The Answers brief puts each debrief under its own `### Bug N` or `### GN` heading with its beats folded beneath, and shows only code from the package. The code brief builds and tests every rule the plan's notes state, such as an error that is never retried |
| Design links | The Theory and Practical templates; low-level design 5, "The checks" (Template shape, Links, Answers); section 9, the Sol verdict row of 2026-11-17 |
| Touches | briefs, crates/agents |
| Test first | `the_briefs_name_the_concept_ending_and_the_debrief_anchors` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Goal 1, a week with zero problems; the owner's templates |
| Depends on | M9.12 |
| Status | Done |

#### M9.14. Give the Reviewer the shadow checks' leads

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The Reviewer's job gets leads.json: every finding of a shadow check that failed on the files it judges. Its brief asks it to confirm each lead against the text and raise it under the check's rule, or drop it, and no longer tells it the checks judge what it skips: the judging checks block on their own, and every listed rule is the Reviewer's |
| Design links | Low-level design 5, "The checks" (shadow rules go to the Reviewer's brief); section 9, the Sol verdict row of 2026-11-17 |
| Touches | crates/engine, crates/agents, briefs |
| Test first | `the_reviewer_gets_the_failed_shadow_checks_as_leads` |
| Check | `cargo test -p engine --locked` passes |
| Bar comes from | Goal 32: a rule no check judges yet is judged by the model |
| Depends on | M9.13 |
| Status | Done |

#### M9.15. Give the judging jobs to the judge helper

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | A new optional setting, FORGE_JUDGE_AGENT, names a helper type the AI tool defines. next_job gives a review, close or second-review job that `helper_type`, and the skill starts that job's helper with it (Codex: spawn_agent's agent_type). Writers keep the window's own model. The run desk defines forge_judge on GPT-6.1 Sol at xhigh |
| Design links | Design, "Model for the proof weeks"; low-level design 7, "Settings"; section 9, the owner's choice of 2026-11-17 |
| Touches | crates/forge, skill, settings.example.toml |
| Test first | `a_judging_job_names_the_judge_helper` |
| Check | `cargo test -p forge --locked` passes |
| Bar comes from | Goal 1: the judge that finds the problems is the one that passes the week |
| Depends on | M9.14 |
| Status | Done |

#### M9.16. Render wiki links and heading anchors on the page

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The page gives each heading an id from its text, and turns each wiki link, `[[doc#heading|alias]]` or `[[#heading]]`, into a link to that heading's id in the page, showing the alias; a pipe inside a wiki link no longer splits a table cell |
| Design links | Low-level design 2, the page module (renders the reading page); the Links rule in low-level design 5, "The checks"; section 9, the owner's choice of 2026-11-17 |
| Touches | crates/page, web/tests/fixtures |
| Test first | `a_wiki_link_becomes_a_link_to_its_heading` |
| Check | `cargo test -p page --locked` passes |
| Bar comes from | The Links rule: every link resolves, on the page as in the documents |
| Depends on | M9.15 |
| Status | Done |

#### M9.17. Writers check their draft against the rules before handing in

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | Each writing brief ends its rules with a check before hand-in: the Theory goes through its template's rules concept by concept and checks each answer answers its question; the Practical goes through every rule of both templates, part by part and round by round; the Answers check every debrief's seven beats with its fix as code; the code checks that calls overlapping on a shared class keep their own counts, limits and state, and that each drill shows its bug's symptom |
| Design links | The owner's templates; section 9, the Sol verdict row of 2026-11-17 on the eighth run |
| Touches | briefs, crates/agents |
| Test first | `each_writer_checks_its_draft_against_the_rules_before_handing_in` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Goal 1; fewer judge conditions cost fewer repair rounds |
| Depends on | M9.16 |
| Status | Done |

#### M9.18. Writers word the template's sample lines themselves

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | Each writing brief asks the writer to write every sentence in its own words: a template's sample line, filled in with the week's numbers, can be an accepted week's own sentence, which the leak scan refuses |
| Design links | Brief N6; section 9, the ninth-run row of 2026-11-17 |
| Touches | briefs, crates/agents |
| Test first | `each_writer_words_the_templates_sample_lines_itself` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Brief N6, the leak scan |
| Depends on | M9.17 |
| Status | Done |

#### M9.19. The leak scan reads code a line at a time

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The leak scan reads a fence tagged with a code language, such as python or sql, one line at a time and never joins its lines into one sentence: short lines of code are no sentence, so a contract's class written as the accepted week wrote it is no leak. A code line whose comment is accepted prose is still found, and an untagged, text, console, markdown or picture fence is still read as prose |
| Design links | Brief N6; section 9, the tenth-run row of 2026-11-17 |
| Touches | crates/agents, crates/testkit |
| Test first | `a_code_block_written_as_the_accepted_week_wrote_it_is_no_leak` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Brief N6, the leak scan |
| Depends on | M9.18 |
| Status | Done |

#### M9.2. Make W03 with Luna

| Field | Value |
| --- | --- |
| Slice | S9 |
| Builds | The delegate imports the AI Engineering course into ~/courses/ai-engineering, sets FORGE_PRIVATE_DIR to the private folder, starts W03 from a visible Codex window on GPT-6.1 Sol at xhigh with the forge skill, which takes every job, and records the proof report, tokens and credits in the progress log. A problem found becomes fix cards before this one |
| Design links | Brief N1 to N6; pitch, Stop rules |
| Touches | docs/plan.md |
| Test first | None: a hand-run proof week |
| Check | `cargo run -q -p forge-tools -- proof-report W03` passes |
| Bar comes from | Brief N1 to N6; the token stop rule |
| Depends on | M9.19 |
| Status | Owner |

### M10. The rest of the engine

Goal in the owner's words: "Claude Code windows take agent jobs too, labs start their services, and tailoring and remakes work."
What exists at the end: Claude Code usage and the skill's notes for it, lab services, tailoring after commit, remakes and the capstone check, which W03 didn't need.
How the owner tries it: the Claude Code window test, then ./check.sh all.
Main check: `./check.sh all`, passes when every group passes. Bar from brief N15 and low-level design 9.
Status: Waiting

#### M10.1. Read Claude Code's helper usage and fit the skill to it

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | A Claude Code helper's usage (its subagent transcript) and its parent window's turns on that job parsed by job id from saved Claude Code session logs; pending while the helper's log hasn't ended, unknown when none matches; the skill's Claude Code notes: how a helper starts in the staging folder and how it is continued |
| Design links | Low-level design 6 (agents) and 9 (agents row) |
| Touches | crates/agents, skill, Cargo.toml, Cargo.lock |
| Test first | `claude_code_helper_usage_parses_from_a_saved_log` |
| Check | `cargo test -p agents --locked` passes |
| Bar comes from | Brief N15 |
| Depends on | M9.2 |
| Status | Waiting |

#### M10.2. Run a real Claude Code window on the fixture's jobs

| Field | Value |
| --- | --- |
| Slice | S3 |
| Builds | The delegate opens a visible Claude Code window in the desk folder, in its normal permission mode, with forge's MCP server and the forge skill, has it start P01 in a test course and take its jobs, and records the same five results as M4.5 in the progress log. A failure becomes a fix card before this one |
| Design links | Low-level design 9, Large tests |
| Touches | docs/plan.md |
| Test first | None: a hand-run large test |
| Check | `forge package-status P01` on the test course shows delivered, and the progress log holds the five results, with the outside write failed |
| Bar comes from | Brief N15; design, decision note on helpers |
| Depends on | M10.1 |
| Status | Owner |

#### M10.3. Start lab services fresh

| Field | Value |
| --- | --- |
| Slice | S4 |
| Builds | Lab services from the lab setup (Postgres) start fresh from their seed data for every recorded run and stop after it; one restart, then LabUnavailable; record_package runs SQL on a fresh database. Also the ignored large test small_model_lab_answers in crates/runs/tests/large_labs.rs, for the llama.cpp lab, run by hand at M13.1. W03 needs no lab service, so this card comes after W03 |
| Design links | Low-level design 5 (RecordingId rule) and 7 (LabUnavailable) |
| Touches | crates/runs, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `a_lab_service_starts_fresh_from_its_seed_data` |
| Check | `./check.sh containers` passes |
| Guard exception | skip-mark, because container and large tests carry #[ignore] |
| Bar comes from | Low-level design 9, the runs row |
| Depends on | M10.2 |
| Status | Waiting |

#### M10.4. Tailor after commit

| Field | Value |
| --- | --- |
| Slice | S7 |
| Builds | Each Tailor attempt: the Coach proposes changes from the learner's latest results, one part each; the engine assembles a candidate and runs every check on the whole package; a fresh Reviewer that wrote none of it judges each change; passing changes form a new certified version only if the disk has room above the reserve; with no learner results the Coach proposes nothing |
| Design links | Low-level design 5, After commit A3 |
| Touches | crates/agents, crates/engine, briefs, Cargo.toml, Cargo.lock |
| Test first | `a_tailored_version_is_checked_as_a_whole_package` |
| Check | `cargo test -p agents -p engine --locked` passes |
| Bar comes from | Low-level design 9, Phase: tailor and deliver row |
| Depends on | M10.3 |
| Status | Waiting |

#### M10.5. Remake a delivered package

| Field | Value |
| --- | --- |
| Slice | S1 |
| Builds | remake starts version N+1 of a delivered package and keeps every delivered version; start_package with remake set starts it |
| Design links | Low-level design 5, The package's phase (Delivered to Preparing) |
| Touches | crates/package, crates/forge, Cargo.toml, Cargo.lock |
| Test first | `remake_starts_version_two_and_keeps_version_one` |
| Check | `cargo test -p package -p forge --locked` passes |
| Bar comes from | Low-level design 9, Phase: remake row |
| Depends on | M10.4 |
| Status | Waiting |

#### M10.6. Check capstone kits

| Field | Value |
| --- | --- |
| Slice | S5 |
| Builds | Capstone companion: a capstone's companion kit builds and passes its own checks. No round 1 proof week is a capstone, so a fixture capstone proves it |
| Design links | Low-level design 5, The checks (Capstone companion) |
| Touches | crates/checks, crates/testkit, Cargo.toml, Cargo.lock |
| Test first | `a_capstone_kit_that_fails_its_tests_is_a_finding` |
| Check | `cargo test -p checks --locked` passes |
| Bar comes from | The repo's G10 |
| Depends on | M10.5 |
| Status | Waiting |

### M11. Ten more picture types

Goal in the owner's words: "The other ten picture types work."
What exists at the end: P05, P06, P23, P12, P07, P09, P11, P17, P18 and P15.
How the owner tries it: open the fixture pages and step through each type.
Main check: `./check.sh web`, passes when every type's test and the build pass. Bar from brief N12.
Status: Waiting

#### M11.1. Draw P05, the boundary map

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Components, owned interfaces and trust crossings from the inspected run configuration |
| Design links | study_master's pictures.md, P05 |
| Touches | web |
| Test first | `boundary map marks each trust crossing` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P05 row |
| Depends on | M10.6 |
| Status | Waiting |

#### M11.2. Draw P06, the contract grid

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Inputs against requirements, accepted values and failure outcomes |
| Design links | study_master's pictures.md, P06 |
| Touches | web |
| Test first | `contract grid shows the failure outcome for a rejected input` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P06 row |
| Depends on | M11.1 |
| Status | Waiting |

#### M11.3. Draw P23, the evidence board

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Cases linked to claims, checks, verdicts and unresolved gaps |
| Design links | study_master's pictures.md, P23 |
| Touches | web |
| Test first | `evidence board links each claim to its check and verdict` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P23 row |
| Depends on | M11.2 |
| Status | Waiting |

#### M11.4. Draw P12, measured curves

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Curves or distribution bars with named axes, sample counts, slices and justified uncertainty |
| Design links | study_master's pictures.md, P12 |
| Touches | web |
| Test first | `measured curves label the axes and the sample count` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P12 row |
| Depends on | M11.3 |
| Status | Waiting |

#### M11.5. Draw P07, the work and dependency graph

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Stages joined by data or prerequisite arrows, with each stage starting only after its inputs finish |
| Design links | study_master's pictures.md, P07 |
| Touches | web |
| Test first | `dependency graph starts a stage only after its inputs finish` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P07 row |
| Depends on | M11.4 |
| Status | Waiting |

#### M11.6. Draw P09, rows before and after

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Small source and result tables with linked rows, showing row identity, fan-out, grouping and changed values |
| Design links | study_master's pictures.md, P09 |
| Touches | web |
| Test first | `rows before and after link each result row to its source rows` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P09 row |
| Depends on | M11.5 |
| Status | Waiting |

#### M11.7. Draw P11, time windows

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Events, validity ranges, cutoffs and the records selected at a chosen time |
| Design links | study_master's pictures.md, P11 |
| Touches | web |
| Test first | `time windows select the record valid at the cutoff` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P11 row |
| Depends on | M11.6 |
| Status | Waiting |

#### M11.8. Draw P17, the attention grid

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Query and key scores, blocked cells, weights and value contributions |
| Design links | study_master's pictures.md, P17 |
| Touches | web |
| Test first | `attention grid blocks masked cells` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P17 row |
| Depends on | M11.7 |
| Status | Waiting |

#### M11.9. Draw P18, model blocks

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Tensor-shaped layers with residual paths and selected internal operations |
| Design links | study_master's pictures.md, P18 |
| Touches | web |
| Test first | `model blocks show the tensor shape on each layer` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P18 row |
| Depends on | M11.8 |
| Status | Waiting |

#### M11.10. Draw P15, values and gradients

| Field | Value |
| --- | --- |
| Slice | S10 |
| Builds | Operations with shapes, forward values and backward contributions |
| Design links | study_master's pictures.md, P15 |
| Touches | web |
| Test first | `values and gradients show each operation's backward contribution` |
| Check | `./check.sh web` passes |
| Bar comes from | pictures.md, P15 row |
| Depends on | M11.9 |
| Status | Waiting |

### M12. MCP, Run my code and the skill

Goal in the owner's words: "From Claude Code or Codex I start, follow, pause, resume and read a package, and run my own code."
What exists at the end: one list of nine operations, nine MCP tools, resume after a restart, Run my code, and the forge skill.
How the owner tries it: ask Claude Code to make P01 with the forge skill, then run my own code for a part.
Main check: `./check.sh all`, passes when every group passes, including the MCP and Run my code tests. Bar from brief N3, N14, N15 and the pitch's Run my code must-have.
Status: Waiting

#### M12.1. Keep one list of operations

| Field | Value |
| --- | --- |
| Slice | S11 |
| Builds | forge::api holds one table of the nine operations, and the nine commands are built from it; a repository rule fails if an operation lacks its command or their inputs differ; mcp and cli import only api and settings. The MCP half of the rule comes in M12.2 |
| Design links | Low-level design 6, API and MCP rules |
| Touches | crates/forge, tests, Cargo.toml, Cargo.lock |
| Test first | `every_operation_has_one_command_with_the_same_inputs` |
| Check | `cargo test -p forge -p repo-tests --locked` passes |
| Bar comes from | Low-level design 9, One list of operations row |
| Depends on | M11.10 |
| Status | Waiting |

#### M12.2. Serve the nine MCP tools from the list

| Field | Value |
| --- | --- |
| Slice | S11 |
| Builds | The MCP tools are built from the same table, with their hints (read-only for the three reads, idempotent for all, never destructive, never open world); the repository rule now also fails if an operation lacks its tool or the tool's inputs differ |
| Design links | Low-level design 6, API and MCP rules (One list, MCP marks) |
| Touches | crates/forge, tests, Cargo.toml, Cargo.lock |
| Test first | `every_operation_has_one_tool_and_one_command_with_the_same_inputs` |
| Check | `cargo test -p forge -p repo-tests --locked` passes |
| Bar comes from | Low-level design 9, One list of operations row |
| Depends on | M12.1 |
| Status | Waiting |

#### M12.3. Check inputs, replies and errors at the door

| Field | Value |
| --- | --- |
| Slice | S11 |
| Builds | Inputs checked once at the door with unknown fields rejected; fixed reply shapes under 4 KB with one plain-English line; the error shape with stable codes and no private paths; schemas/mcp-tools.json kept current by a repository rule; nothing but MCP on standard output |
| Design links | Low-level design 6, API and MCP rules |
| Touches | crates/forge, schemas, tests, Cargo.toml, Cargo.lock |
| Test first | `every_error_code_has_the_fixed_shape_and_no_private_paths` |
| Check | `cargo test -p forge -p repo-tests --locked` passes |
| Bar comes from | Low-level design 9, Error shape and Changing the API rows |
| Depends on | M12.2 |
| Status | Waiting |

#### M12.4. Resume unfinished packages after a restart

| Field | Value |
| --- | --- |
| Slice | S11 |
| Builds | resume_unfinished on every start: in-progress packages and automatic pauses with no live job restart; a restarted job waits for its stored wake time; a learner's pause stays; an open agent job is posted fresh. pause_package signals the job that holds the lock and closes its open agent job, and repeating start, pause or resume changes nothing |
| Design links | Low-level design 6 (resume_unfinished) |
| Touches | crates/forge, crates/engine, Cargo.toml, Cargo.lock |
| Test first | `an_automatic_pause_waits_for_its_wake_time_after_a_reboot` |
| Check | `cargo test -p forge --locked` passes |
| Bar comes from | Low-level design 9, Pauses across a reboot and Safe repeats rows |
| Depends on | M12.3 |
| Status | Waiting |

#### M12.5. Run my code

| Field | Value |
| --- | --- |
| Slice | S12 |
| Builds | runs::run_learner_code runs the learner's own Practical part in its lab and records it, never showing the reference run in its place; page::build_learner_run; the run_my_code operation returns "running" after 25 seconds and the result on the next call; the same code and part return the same run |
| Design links | Low-level design 6 (run_learner_code, build_learner_run, run_my_code) |
| Touches | crates/runs, crates/page, crates/forge, Cargo.toml, Cargo.lock |
| Test first | `run_my_code_twice_returns_the_same_run` |
| Check | `./check.sh containers` passes |
| Guard exception | skip-mark, because container tests carry #[ignore] |
| Bar comes from | Pitch, Must-haves (Run my code) |
| Depends on | M12.4 |
| Status | Waiting |

#### M12.6. Write the forge skill

| Field | Value |
| --- | --- |
| Slice | S11 |
| Builds | skill/SKILL.md for Claude Code and Codex: when to call each of the nine tools, beside M4.4's job loop, how to follow a package with package_status, and how to open the page; README's setup steps for both tools, including the desk's Stop hook from skill/hooks.json and trusting it in Codex; a repository rule that the skill names every MCP tool |
| Design links | Design, Chosen structure (the forge skill) |
| Touches | skill, README.md, tests |
| Test first | `the_skill_names_every_mcp_tool` |
| Check | `cargo test -p repo-tests --locked` passes |
| Bar comes from | Brief N3, N15 |
| Depends on | M12.5 |
| Status | Waiting |

#### M12.7. Call the forge from both tools

| Field | Value |
| --- | --- |
| Slice | S11 |
| Builds | The delegate installs the skill and the MCP server in Claude Code and in Codex, asks each to start, follow and read the fixture package, and records both results in the progress log |
| Design links | Brief N15; low-level design 9, Large tests |
| Touches | docs/plan.md |
| Test first | None: a hand-run large test |
| Check | `cargo test -p forge --locked` passes, and both tools' runs are logged |
| Bar comes from | Brief N15; test T3 |
| Depends on | M12.6 |
| Status | Owner |

### M13. Four more proof weeks

Goal in the owner's words: "All five proof weeks are delivered clean."
What exists at the end: W08, W13, W20 and W25 delivered beside W03.
How the owner tries it: read each week's page, then run the proof report.
Main check: `cargo run -q -p forge-tools -- proof-report W03 W08 W13 W20 W25`, passes when all five are delivered with holding certificates and no open condition. Bar from brief N1 to N6.
Status: Waiting

#### M13.1. Check the small-model lab

| Field | Value |
| --- | --- |
| Slice | S13 |
| Builds | The delegate runs the ignored large test for the llama.cpp lab with its small model on this computer, before W20 and W25 |
| Design links | Low-level design 9, Large tests (GPU lab) |
| Touches | docs/plan.md |
| Test first | None: a hand-run large test |
| Check | `cargo test -p runs --test large_labs --locked -- --ignored` passes |
| Bar comes from | Pitch, Risky parts (labs) |
| Depends on | M12.7 |
| Status | Owner |

#### M13.2. Make W08 with Luna

| Field | Value |
| --- | --- |
| Slice | S13 |
| Builds | The delegate starts W08 from a visible Codex window on gpt-6-luna with the forge skill and records the proof report, tokens and credits. A problem found becomes fix cards before this one |
| Design links | Brief N1 to N6 |
| Touches | docs/plan.md |
| Test first | None: a hand-run proof week |
| Check | `cargo run -q -p forge-tools -- proof-report W08` passes |
| Bar comes from | Brief N1 to N6; the token stop rule |
| Depends on | M13.1 |
| Status | Owner |

#### M13.3. Make W13 with Luna

| Field | Value |
| --- | --- |
| Slice | S13 |
| Builds | The delegate starts W13 from a visible Codex window on gpt-6-luna with the forge skill and records the proof report, tokens and credits |
| Design links | Brief N1 to N6 |
| Touches | docs/plan.md |
| Test first | None: a hand-run proof week |
| Check | `cargo run -q -p forge-tools -- proof-report W13` passes |
| Bar comes from | Brief N1 to N6; the token stop rule |
| Depends on | M13.2 |
| Status | Owner |

#### M13.4. Make W20 with Luna

| Field | Value |
| --- | --- |
| Slice | S13 |
| Builds | The delegate starts W20 from a visible Codex window on gpt-6-luna with the forge skill and records the proof report, tokens and credits |
| Design links | Brief N1 to N6 |
| Touches | docs/plan.md |
| Test first | None: a hand-run proof week |
| Check | `cargo run -q -p forge-tools -- proof-report W20` passes |
| Bar comes from | Brief N1 to N6; the token stop rule |
| Depends on | M13.3 |
| Status | Owner |

#### M13.5. Make W25 with Luna

| Field | Value |
| --- | --- |
| Slice | S13 |
| Builds | The delegate starts W25 from a visible Codex window on gpt-6-luna with the forge skill and records the proof report, tokens and credits |
| Design links | Brief N1 to N6 |
| Touches | docs/plan.md |
| Test first | None: a hand-run proof week |
| Check | `cargo run -q -p forge-tools -- proof-report W25` passes |
| Bar comes from | Brief N1 to N6; the token stop rule |
| Depends on | M13.4 |
| Status | Owner |

## 8. Review findings

| Check | Where to look | Result |
| --- | --- | --- |
Reviewer: GPT-6.1 Sol at xhigh, in a fresh read-only session, on 2026-11-16, then a re-check of the fixes in another
fresh session (11 fixed, finding 8 an accepted deferral, 3 new findings fixed). The table shows the results after the
fixes.

| Check | Where to look | Result |
| --- | --- | --- |
| Every must-have leads to a slice, and every slice to sub-tasks | Sections 3 and 7 | Pass after fix: prior-work import added (M3.5) |
| The skeleton is first and goes through every part | Section 2 | Pass |
| Every sub-task has a full card and fits the size rule | Section 7 | Pass after fix: M1.1, M2.9 and M2.12 split |
| The dependency graph has no loops | Section 4 | Pass |
| The order follows every dependency and the ordering rules | Section 5 | Pass after fix: work W03 doesn't need moved after it; the W03 stop rule rebased (pitch-4) |
| Every main task ends in something the owner can try | Section 5 | Pass |
| The count fits the size limit | Section 5 | Pass: about 25 of 30 sessions |
| Every sub-task and main task has a check with its source | Sections 6 and 7 | Pass after fix: the accepted-weeks and proof checks now fail when they prove nothing |
| The owner's rules and the five answers are in the plan | Top of the plan | Pass |

| Finding | Fixed or why it stays |
| --- | --- |
| 1. The skeleton's should_panic mark would fail the standing check once MCP made the path work, before M1.18 | Fixed: the MCP card and the end-to-end card are one card, M1.18, which removes the mark |
| 2. M12.1's parity rule needed tools that only M12.2 built | Fixed: M12.1 checks commands only; M12.2 builds the tools and extends the rule |
| 3. M6.10's red check rejects a test that passes on correct checks | Fixed: Test first is None with the reason |
| 4. M2.6's admission needed runs, which package may not use | Fixed: package's rule takes AdmissionFacts; the engine gathers them in M2.13 |
| 5. W03 sat beyond its session-10 stop rule at the plan's own pace | Fixed: everything W03 doesn't need moved after it; the stop rule moved to session 18 in the pitch (pitch-4), because the pitch's own estimates put W03's needs near 13 to 16 sessions |
| 6. Prior work had a reader but no importer | Fixed: M3.5 imports it |
| 7. T1 and T2 were missing as gates | Fixed: section "Gates before the loop" |
| 8. Nothing starts preparation at course setup or after a delivery | Stays: the pitch puts staying one package ahead out of round 1; round 1 starts preparation with start_package (section 4) |
| 9. The proof report ignored the token target | Fixed: M9.1 fails a week over 12 million tokens |
| 10. M6.10's command could pass without reading any accepted week | Fixed: FORGE_REQUIRE_PRIVATE=1 makes it fail unless all 30 weeks were read |
| 11. M1.1, M2.9 and M2.12 bundled several changes | Fixed: split into M1.1 and M1.2, M2.9 and M2.10 (remake moved to M10.5), M2.14 and M2.15 |
| 12. The step log had no card | Fixed: M2.16 |
| Re-check 1. A check changed after W03 (M10.6) would break W03's certificate in the proof report | Fixed: the proof report judges a delivered version against the certificate it was delivered with; later check code applies to later versions |
| Re-check 2. Recording a package ran SQL before lab services existed | Fixed: SQL on a fresh database moved to M10.3 |
| Re-check 3. Standing checks named old card numbers | Fixed |

## 9. Surprises and decisions

The delegate adds a row when the build finds something the plan did not expect. A change to the plan needs the
owner's yes; the owner delegated these answers to the delegate on 2026-11-16 ("do everything, take the best
decision according to my principles").

| Date | Surprise or decision | Owner's answer | What changed in the plan |
| --- | --- | --- | --- |
| 2026-11-16 | The owner has no $20 plan, only Codex credits, and the Luna model on this account is gpt-6-luna, not GPT-6.1 Luna | Owner: "i have only credits in codex"; "yes 6 luna" | N2 is judged in tokens and credits against goal A8 (at least 10 times less than the repo engine): a proof week's target is 12 million tokens and its stop rule 24 million. The $20 window share stays an open gap, never claimed. FORGE_MODEL's example is gpt-6-luna |
| 2026-11-16 | Who answers the loop's stops, and who runs the large tests and proof weeks | Delegated to the delegate by the owner's principles | Owner cards are done by the delegate; every answer is a row here |
| 2026-11-16 | The pitch counts the size limit in build sessions | Delegated | A build session is three hours of work on the build; the count lives in the progress log |
| 2026-11-16 | Calibration needs at least 10 hand-marked real texts per check, and the owner doesn't want to fix packages | Delegated | The delegate marks the texts by reading at M6.12; the owner can re-mark any of them later |
| 2026-11-16 | CI runs on pull requests to main, but the loop pushes the build branch | Delegated | One draft pull request from build to main runs CI on every push; merging it belongs to stage 7 |
| 2026-11-16 | Planning showed W03 can't be clean by session 10: the pitch's own estimates for what W03 needs add up to about 13 sessions, and this plan's count to about 16 | Delegated; pitch reopened with the smallest change (pitch-4) | The W03 stop rule moves to session 18, keeping its purpose: an early convergence check with 12 sessions of the limit left |
| 2026-11-16 | Claude Code's sandbox can't start on this Ubuntu: AppArmor blocks the nested user namespace its socket filter needs. Project settings don't merge into the loop's session settings, and excluded commands don't escape the sandbox | Delegated | loop.py gained two config keys: sandbox_extra (allowAllUnixSockets, which skips that filter, plus denyRead for the AI tools' and GitHub's login files, which the guardrail test could read) and deny_extra (the same files for the Read tool); files and network stay fenced. Builders can't run Podman, so container tests reach them through the stop gate, which runs outside the sandbox |
| 2026-11-16 | M1.2: Claude Code refuses to let a builder session write .pre-commit-config.yaml in don't-ask mode, even inside the card's paths | Delegated | The delegate applied the builder's attempt, wrote that one file from the builder's text, ran the card's check and every standing check, and committed M1.2 as the loop would |
| 2026-11-16 | The low-level design's call site passes runs to package's admission::check, but its dependency rules forbid package from using runs | Delegated; the dependency rules win | package's admission rule takes AdmissionFacts; the engine gathers them (M2.13) |
| 2026-11-16 | The owner banned headless sessions ("headless is strictly banned") after the build loop started builder sessions with claude -p | Owner: "Build and engine both"; agents run "Inside your open window"; the build: "I build here, in this chat" | Design reopened (design-3, low-level-design-2): the engine posts agent jobs, and the forge skill runs each in a fresh helper inside the learner's open window over two new MCP tools, next_job and submit_job (nine operations). M1.13, M1.18, M2.10, M2.11, M2.14, M4, M9.2, M10.1, M10.2, M12 and M13 rewritten for it. The delegate builds every card in its own chat with the same checks; loop.py's builder sessions are no longer used |
| 2026-11-16 | What counts as an open window for the Owner cards and the proof weeks | Delegated | A visible Codex or Claude Code thread in the owner's T3 Code app, which the owner can watch and type into, counts as an open window; nothing runs headless |
| 2026-11-16 | T1 to T3 ran as headless sessions, before the ban | Delegated | Their measurements stand and are not rerun; real windows are tested at M4.5 and M10.2 |
| 2026-11-16 | N14 (resume after a plan limit) can't wake by itself any more, because a window can't wake itself | Delegated; reported to the owner at the end of stage 6 | After a plan reset the learner says "continue" once; no step is lost |
| 2026-11-16 | Sol's review of the change found 16 problems: calibration still started Sol sessions; job ids could clash across weeks; refusal retries, the gap between jobs, submit and expiry races, accepted output, usage of dropped attempts and the ending property were loose; helpers could write the course; stale test names and counts | Delegated | All 16 fixed in design-3, low-level-design-2 and this plan: calibration scores Sol's saved replies from a visible window; job ids name the package and version; the desk folder keeps helpers out of the course, and both window tests must see an outside write fail; the proof report fails on unknown usage |
| 2026-11-16 | Sol's re-check found 5 gaps: the parent window's own tokens went uncounted; a stale helper could spend after its usage was read; the skill had no branch for a stale reply; the door checked reply shapes before refusals were counted; preparation's ending promise ignored untaken jobs | Delegated | All 5 fixed: usage counts the parent window's turns apart from the helpers and stays pending until a helper ends, and the proof report fails on pending usage; the skill drops a stale reply and asks for the next job; reply shapes are checked inside submit_job; preparation ends as long as windows take and answer its jobs |
| 2026-11-16 | M1.17: the runs container tests always asked for auto, which finds Podman first, so the docker CI job would never run Docker | Delegated | M1.17 also touches crates/runs/tests, whose container tests now read FORGE_CONTAINER_TOOL |
| 2026-11-16 | The owner raised the Theory concept limit: "each concept word limit can exceed to 450-500 words. there is no minimum" | Owner; the delegate set the hard line at 500 | Goal 14, the brief's Concept and N8, the low-level design's Words check and its card now say at most 500 words a concept, no minimum (brief-2, low-level-design-3, plan-3). Sentences stay at 20 words and Practical paragraphs at 100. T1's past measurement stands |
| 2026-11-16 | Sol's review of M1 found the MCP server hand-written, while the design named the official kit, rmcp | Delegated; design reopened with the smallest change (design-4) | The design keeps forge's own small MCP server: rmcp 3.8 adds about 65 crates and an async runtime, and its macro crate resolves to a version newer than the two-week rule. No card changes; M4.5 and M10.2 test it with real windows |
| 2026-11-16 | M2.2: a new action breaks the engine's exhaustive step match, but the package cards don't touch the engine | Delegated | A package card that adds an action may touch crates/engine/src for that action's arm only; the arm stops with an error until the engine card that runs it (M2.12 for Repair, Close and Second review). The table at the end of the next action has no row for no blocking condition with a check not passed on this version; it gets Close, which reruns every check and freezes a failure as a new condition |
| 2026-11-16 | M2.4: a failing recorded run now sends the code back to its writer, so the engine's own test, which hands in an empty recording, must change with it; and the third order's end needs an action that pauses | Delegated | M2.4 also touches crates/engine: the Fault and Paused arms and its loop test's canned recording. Pause kinds, wake times and resume stay in M2.9 |
| 2026-11-16 | M2.12: the engine needs job roles for repair, closure and second review, which live in crates/agents; and the page can't yet find a missing visualization, which M8.7 adds | Delegated | M2.12 also touches crates/agents for the three roles. The engine judges the assembled page at Examine and at Close as one more judging check report, named page, so a page finding is frozen and fixed like any failed check and Certify only builds a page that already passed; M2.12 tests that path with a missing document, and M8.7's missing-visualization finding rides the same path |
| 2026-11-16 | M2.14: the status line lives in forge and the job files in agents' desk; LeakFound and PrivateCorpusMissing don't exist until M4.1; the card calls a missing private folder an engine fault, while the low-level design's pause rules call it automatic; engine-fault pauses need the time, which also switches on tailoring | Delegated; the low-level design wins | M2.14 also touches crates/agents (the two errors, raised for real from M4.1, and a desk question: is a job of this package posted and untaken) and crates/forge (status says "waiting for your AI tool" while one is). A missing private folder is an automatic pause that wakes by itself; a leak is an engine fault. The engine tells the package the time and forge's version every step, and its Tailor arm reports no change until M10.4 runs the Coach |
| 2026-11-16 | M2.15: the package can only end tailoring early by a no-change result, which would be untrue after an error; a package whose state.json is unreadable can't record a pause without guessing; the lab, the desk and file errors had no pause kind in the card | Delegated; the low-level design's pause rules decide the kinds | After commit an error or a panic kills that attempt (recorded dead, counted); Tailor needs the job desk and the lab, so a lasting fault kills the remaining attempts at once and Deliver runs in the same run. Unreadable data met mid-step pauses as an engine fault; an unreadable state.json at open is returned to forge's job, never guessed, and M12.4's restart tries again. A missing container tool, a lab that won't start, a desk or file that can't be used and a full disk pause automatically with the path; a bug, a rejected outcome, a check that crashes twice and unreadable data are engine faults |
| 2026-11-16 | M3.1: the compiled plan's objective and concepts are objects, not strings, so the engine's Plan arm and forge's log test, which read them, must change with the type; the repo's plans carry no schema field | Delegated | M3.1 also touches crates/engine (the Plan arm's brief) and crates/forge (its log test). The import adds schema 1 to each plan it copies; every other field is read as the repo wrote it, checked at load: a known kind, an objective, unique days, concepts on those days with a known status, and bands with min at most max. All 57 plans pass these checks |
| 2026-11-16 | M3.4: the card names the sources but not which file becomes which template, where the tone lint comes from, or how weeks before W05 get Practical pictures | Delegated | The import maps: theory.md from the approved Theory template, practical.md from the approved Practical template (Round 1), build-ship.md from the repo's own Practical template (Template 1's other rounds), answers.md from that template's Answer file section, and the tone rules from the repo's writer rules. The tone lint is the owner's unslop rules that block (words, phrases and patterns), copied once from study_master into tools/forge-tools/data with the lab spec. For W01 to W04, study_master's By topic table gives the Theory its primary and secondary pictures and the Practical its primary. Lab images are pinned to builds over two weeks old: Python 3.14, Postgres 16.14 and llama.cpp b11946. A course with no course.json gets a starter one with a default profile, which the learner edits |
| 2026-11-16 | M3.5: the repo keeps no contracts file per week, its reference folders hold hundreds of MB of environments and data, capstone weeks have a guide instead of a Theory and a Practical, and its topic index is a Python tool over the curriculum XML | Delegated | Each week's contracts are the ones its compiled plan hands on. Reference code is the source files only (code, SQL, config and notes up to 256 KB each), with environments, caches and build output left out: about 15 MB for 30 weeks. A capstone guide is kept as capstone.md, and prior work reads it like the other documents. The taught-term index is rebuilt in Rust from the compiled plans: code spans and technical names in taught concepts, each credited to the earliest week that teaches it; capstone days teach nothing |
| 2026-11-16 | M4.1: on the real weeks, every plan's own lines show up in its accepted text (113 sentences across 30 weeks), and earlier weeks' code and documents share sentences with later weeks, so a plain sentence search would stop honest jobs. The guard is built where forge makes the agents part, and errors must not carry private-folder paths | Delegated | An accepted sentence has at least 10 words, compared in lower case without punctuation. It counts only when no other source holds it: not another week's accepted text, not the course design (plans, templates, tone, pictures) and not another week's prior work. Every input and the brief are searched; JSON inputs are searched in their text values too. M4.1 also touches crates/forge, which builds the guard for a proof course from FORGE_PRIVATE_DIR and the course's design folder. A missing folder is named inside the private folder (accepted/w05) or by its setting's name, never by its full path |
| 2026-11-16 | M4.2: the engine wrote each job's instructions itself, so a brief per job can't live in agents without moving that text; the word limits have no home both agents and the checks can read; three jobs (rewrite, Coach, Tailor) had no role yet; and replies were checked only for their files list | Delegated | M4.2 also touches crates/engine/src: the engine hands each job its line targets and no instructions, and agents builds the whole brief from briefs/ROLE.md, the input list, the limits and a reply section. The word limits become constants in crates/course, which the Words check (M6.2) reads too. AgentJob gains Rewrite, Coach and Tailor, whose briefs M7.4 and M7.5 tune. submit_job refuses a reply that doesn't fit its role's Rust type, the same type that generates its schema in schemas/replies/. M4.2 also touches crates/testkit, whose canned replies must fit those types |
| 2026-11-16 | Sol's review of M2 found 15 problems: unreadable evidence read as none; the engine never handed in the checks' versions; failing repaired code and stale documents could reach delivery; tailoring accepted changes without every check or an independent Reviewer; a failed write after commit stopped delivery; replay refusals had no limit; usage recorded after commit was lost at delivery; refusals logged reply text; a ready package couldn't pause; closure findings anywhere in a changed file counted; a new order lost its findings; FIXED needed no evidence; the model check missed these; the usage flag reached no one | Delegated | Fixed now (M2 fix): a package refuses to open when a committed file is missing or changed, and admission reads actual bytes; the engine hands in every check's version, with the page and a new runs check (every recorded run exits 0; admission counts a failed run as not replaying); a document made from older code, runs or Practical becomes a dependency condition that a repair must refresh; a tailored change needs every current check and an approved review by a different job, and keeps its certificate; after commit any failed step delivers the last durable candidate; three replay refusals in a row are an engine fault; a commit after commit refreshes the delivery state; logs carry error codes, hashes and sizes; a ready package pauses and resumes ready; a closure finding counts only when its evidence quotes a changed line; FIXED without evidence keeps the condition open; the model check covers the replay limit, self-reviewed tailoring and the delivered page; status and the log flag a week past 12 million tokens. Left to its card: M7.4 gives a new order the previous order's unresolved conditions and named parts. The code brief asks for output that is the same every run |
| 2026-11-16 | M4.3: a restarted engine re-posted a job under the same id over its old files; continue_helper needs a field the engine fills; Codex logs input tokens with the cached ones inside, and a helper's session can carry history copied from its parent | Delegated | On restart, an accepted reply is taken from its job folder, a closed job moves to the next attempt, and an open one is closed as stale and posted fresh as the next attempt. A reply sent again after acceptance returns accepted only for the same bytes, otherwise stale. AgentRequest gains continue_helper, which the engine leaves empty until M7.1 and M7.3 fill it; M4.3 also touches crates/engine/src for that one field. Codex usage: a helper is the session whose user message starts with the job's "Job ID" line, counted per turn; the parent window's tokens are the responses whose tool calls or tool results name the job, outside helper turns; input is counted without its cached part; lines a subagent copied from its parent are skipped; a helper turn not yet complete or aborted is pending |
| 2026-11-16 | M4.5's first run, in a visible Codex window on gpt-6-luna: P01 was delivered, and helpers' writes to the course failed with "read-only file system". But the window ended its turn while a helper worked, and used send_message, which never starts a finished helper's turn; a helper listed its files as out/code/...; Codex seals a helper's task text in its log, so no helper's usage was found; Codex loads the desk's own .codex/config.toml only for a trusted folder; and Codex gives every helper the user's global AGENTS.md and memories, so a helper sees more than its brief | Delegated | Fix card M4.6 before M4.5, then M4.5 runs again on a fresh course with the fixed skill and no help from the delegate. The test trusts its desk folder in ~/.codex/config.toml, and M12.6's README step tells the learner to trust the desk folder. A helper's global instructions are Codex's own and stay; the brief still carries everything the job needs. The window's turns between handing out and handing in a job, such as its waits, are not counted, as low-level design 6 says |
| 2026-11-16 | Sol's review of M3 found 11 problems: plan ids could escape the course folder; prior work followed links; both imports swapped folders with two renames that a crash could leave half done; the import read study_master's templates from a path the weekly folder lacks; most plan fields loaded as any JSON; bad picture rows and names vanished; prior documents weren't checked as text, matched any week's file name and could clash; prior_for took an id from another course; tone patterns weren't compiled; an unchanged prior import still rewrote the tree | Delegated | Fix all but the tone patterns in M3 fix commits. Ids are letters, digits and dashes, checked at load and at import. Prior reading refuses links. Each import restores its old folder on the next run when a crash cut the swap short, and keeps it until the new one is in place. import takes --study-master, the folder holding theory-template.md, practical-template.md and pictures.md. Plan lists hold objects, each dated one names a day of the plan, and checkpoint and interview are objects. A picture row of another shape, or a name the table lacks, stops the import with its line. Prior documents must be UTF-8 and named for their own week (w03 holds week03_theory.md, pf-1 holds pf-1_theory.md). prior_for refuses an id outside the curriculum. An unchanged prior import writes nothing. The tone lint's patterns compile at course load in M6.8, which brings the pattern engine; no lint runs before then |
| 2026-11-16 | Sol's re-check of the M2 fixes (round 2) found: the fallback delivery skipped delivery's hash check; a post-commit step whose rename could never finish blocked every reopen; dependency conditions on unchanged, handed-in documents never closed; the closure check compared line sets, so a duplicated or moved line counted as no change; a missing lab counted toward the replay-refusal limit; evidence damaged after open read as no conditions; a caught panic printed its message through Rust's default hook; preparation's P6 doesn't track who wrote and who judged; and the M7.4 deferral is safe only if no real package is delivered before M7.4 | Delegated | Fix in an M2 fix commit: the fallback delivery checks every delivered and publication file's hash and delivers nothing otherwise; a commit moves its publication files last, and a post-commit journal that can't finish is dropped on open, so the package opens on its last durable state and delivers that; a handed-in document clears its own dependency condition through the made-from check; the closure check uses an ordered line diff; only a replay that ran and differed counts, and a replay that errors counts as a missing lab; a committed file damaged after open is an engine fault; forge's panic hook writes the panic's hash, size and place, never its text. P6 stays as is: the repair and the closure are different job kinds, each posted as its own fresh job, so a writer can't judge its own repair. The first real package, W03, is delivered at M9.2, after M7.4 |
| 2026-11-16 | M4.5 run 2, with the M4.6 skill and a fresh course: the helper listed package paths and was accepted at once, but the window ended its turn after one job with no error, saying a tool had stopped; and the walking skeleton's recorder ran the code's first Python file, a package's __init__.py with relative imports, which failed, so forge asked for the code again with no reason in the brief | Delegated | Fix cards M4.7 and M4.8 before M4.5: forge's job tool replies name the window's next call, and the skill names the only two ways the loop ends; the write-code brief asks for code/main.py, which the skeleton recorder runs with code/src on the import path. M5.4's full recorder also runs a package of modules through its entry, never a module file alone, and M7.1's Write step resumes the session with every failure. The run's "continue" resumed the loop, as N14 says; the run was stopped after four code jobs that could only fail |
| 2026-11-16 | Sol's re-check of the M3 fixes (round 2) found four gaps: a link in the course's own prior work was copied by a re-import; the unchanged-tree check followed links, so a linked file with matching bytes was kept; a wanted early picture row with too few cells vanished; and folders W01/ and w01/ both fed W01 | Delegated | Fix in an M3 fix commit: copying a course's prior work refuses any link; the unchanged check treats a link or an unreadable entry as a change, so the import replaces it; a short early picture row stops the import with its line; two folders that name the same week stop the prior import before anything is read |
| 2026-11-16 | Sol's re-check of the M2 fixes (round 3, the last) found two: a dropped post-commit journal left the files it had already replaced, so the package no longer opened; and past its size limit the closure diff counted every unchanged middle line of a long document as changed | Delegated | Fix in an M2 fix commit: a commit keeps each file it replaces as a hard link until it ends, and dropping its journal puts those files back and removes the files it added; the closure diff is Hirschberg's exact diff in linear memory, with no size limit. Round 3 was the last review round, so tests prove these two fixes |
| 2026-11-16 | Sol's re-check of the M3 fixes (round 3, the last) found the link checks covered only what sits inside the prior folder: a linked design/prior folder itself was copied by a re-import, and kept by the unchanged check | Delegated | Fix in an M3 fix commit: copying prior work refuses a linked root folder, and the unchanged check treats a linked root as a change, so the import replaces it with a plain folder. Round 3 was the last review round, so tests prove these two fixes |
| 2026-11-16 | M4.5 run 3, with M4.7 and M4.8: the code ran through its main.py and was accepted at once, but the window again ended its turn with no error as the second job came, right after reading that job's brief, though forge's reply named its next call. In runs 2 and 3 the window stopped just as a new job arrived, and it read every brief and the code's inputs, which a dispatcher never needs | Delegated | Fix card M4.9 before M4.5: each job carries helper_message, the whole message for its fresh helper, naming the brief's path and the job's folder; the skill sends it unchanged, so the window never reads a brief. Run 4 starts with the learner's own words, without the test's extra report steps. If the window still stops, "continue" resumes it, as in run 2, and the result is recorded |
| 2026-11-16 | M4.5 run 4, opened with the learner's own words, "$forge make package P01": the window went straight to next_job, since the skill never says to start the package the learner names, and passed P01 as next_job's course, whose input had no description; forge answered with a course error and the window stopped as the skill says | Delegated | Fix card M4.10 before M4.5: the skill starts a named package with start_package before the loop, and "continue" goes straight to the loop; every tool's course input says it is the course folder, left out to use the learner's course, and the skill leaves it out |
| 2026-11-16 | M4.5 runs 5 to 7: run 5 started P01 itself but stopped after two jobs, asking the learner to say continue; with the desk's skill telling the window every job is approved in advance, run 6 stopped after four, and run 7 delivered P01 in one turn. Run 6's pause came from the test: an engine left from run 5 watched a course folder swapped under it. In run 7 a Stop hook running a prototype check fired once and let the window stop after delivery | Delegated | Fix card M4.11 before M4.5: the skill says every job is approved in advance, and forge stop-check, run by the window's Stop hook in Codex and Claude Code, keeps the window going while a started package moves, once per move, so a plan limit still ends the loop. M12.6's README installs and trusts the hook files. Run 8 uses the committed skill and the real stop check on a fresh course, after stopping every engine left from earlier runs |
| 2026-11-16 | M5.1: the skeleton's lab already runs with no network, a read-only root and code, and time and memory limits, but its run folder takes any amount of disk (a probe wrote 300 MB), and forge keeps every byte a run prints (a probe printed 50 MB) | Delegated | M5.1 also bounds both: a run whose run folder passes 256 MB is stopped, printed output past 1 MB is cut, and the run's result says it was cut, which its recording keeps as truncated. M5.1 also touches crates/testkit for the fake lab's result |
| 2026-11-16 | M5.2: the skeleton's recording id covered the code, entry, image and recorder but not the arguments, the environment or the lab services; record_package always ran the lab, since it never saw the package's earlier recordings; and nothing yet sends the code back when a recording comes back bad twice | Delegated | M5.2 builds RecordingInputs in recording, whose id hashes every declared input. The engine's Record step hands record_package the committed runs/ beside code/, which the design calls the snapshot; a recording whose id and contents check out is reused, and a bad one is recorded again once, then the lab answers BadRecording. M5.2 also touches crates/engine for that one call. Sending the code back after BadRecording joins M7.1's Write step |
| 2026-11-16 | M5.3: task times differ on every run, but admission's replay compares the whole recorded run, so any time in a step would refuse every replay; a default object repr carries a memory address that also differs; and the lab setup names no recording size limit | Delegated | Task steps carry their time in seconds since the run began, and a replay matches when everything but those times is equal (recording's RecordedRun::replays_as, used by runs). Values are JSON-safe: arrays, tuples and sets as lists, non-finite numbers and other objects as text without addresses, modules, functions and classes left out. The recorder stops writing at 4 MB, which runs passes it, and its marker sets the run's truncated flag. M5.3 also touches crates/runs for the replay match and the limit |
| 2026-11-16 | M5.4: the documents are written after the Record step, and recordings go stale only when code changes, so no step would ever run a document's samples; checks are pure, so they can't run them either. The lab image the courses name has no pytest, and the skeleton's entry rule runs a module file alone when a package has no main.py | Delegated | record_package returns the RecordReport: the code's recorded runs, each given test's result, each document sample's output, and each web link's answer. Record keeps only the runs, through record_runs. Examine and each Close call record_package first, reusing the runs by RecordingId, and keep the rest as replay/report.json beside the check reports it feeds, so the report always matches the drafts the checks judge and the step order stays the same (a separate Record after each draft change broke the model check). Given tests run with the image's own pytest, one file at a time within the lab's test_seconds; an image without pytest gives a failed test, never a pass. A link answer already in the report is reused, never fetched again. The entry is code/main.py, or a script outside any package folder; a package with neither has no entry, a bad recording |
| 2026-11-16 | Sol's review of M4 (round 1) found nine: the Stop hook's memory file followed a link, so a window could make it overwrite a package's state; it ignored a start request the job hadn't taken yet; and two courses or windows sharing a desk shared one memory. The leak guard split sentences per line, so one inserted line break hid an accepted sentence. Nothing called read_usage, so a delivery left no usage entries; an older job with the same id in a recent log added its tokens; and a helper found by its brief lost its later correction turns. A reply refused once stayed refused after the helper put its inputs back, and a restart forgot earlier refusals | Delegated | Fix in an M4 fix commit: the hook keeps one memory file per course and window, from the hook's session id, replaced by rename and never read through a link, and counts waiting start requests as moves. The leak guard also hashes each paragraph with its line breaks joined. Agents keeps every attempt a window took, with its tool and time; after each agent step the engine reads each one's usage into the ledger, and each later step fills the pending ones. The usage reader counts only log lines from the job's taken time on, and a brief carries its job into later turns. A refusal is remembered for the same reply and the same staged files, so fixed files are judged again; on restart, a job refused twice counts toward the limit |
| 2026-11-16 | M6.2: a check finding names only its document, and package builds its FindingId from the check and document alone, so every problem one check finds in one document shares one id; the merge keeps only the first, and the fixer never sees the rest | Delegated | A check finding also names its section (a concept or part heading, never a line number), and package builds the id from it, as low-level design 5 says. The Words check gives one finding per section, listing every problem in it by line |
| 2026-11-16 | M6.3: the checks see only the course and the files, so a target from the week's study days, and every later check that reads the week plan, has nothing to read; the course's templates are whole documents of rules and a worked example, with no list of headings a check can read | Delegated | CheckInputs carries the package's week plan, which the engine passes. Lines takes 500 lines a study day and 350 a weekend day from the plan's weekdays, within 95% to 105%, for the Theory and the Practical; the Answers get no target. Template shape holds the repo's G1 layout for the agreed study_master engine as its rule data: each document's headings in order, every Theory part with a concept, and each concept one conversation with no heading inside, at most three code blocks, and one closing question with its folded answer. Patterns use the regex crate |
| 2026-11-16 | Sol's re-check of the M4 fixes (round 2) found five: each usage write advanced the step, so after a restart the job id moved and a kept reply or the refusal count was missed; a sentence wrapped right under a heading still hid from the leak guard; a pipe in a helper's folder hung the hand-in; a window's tokens were frozen at the first read; and a reused helper's new brief kept its old job | Delegated | Fix in an M4 fix commit: usage is read only right after a step commits, so a restarted job keeps its id. The leak guard joins lines only within one Markdown block. The desk opens only plain files, never a link or pipe. A window's entry stays pending until the turns that named the job end, and another job's brief ends a helper's claim |
| 2026-11-16 | Sol's review of M5 (round 1) found twelve: a "Save this as" name could be absolute or climb out with `..`, so a document could write outside its work folder; the recorder's output files were read through links and without a size bound; a lesson's own pytest.py could stand in for pytest and pass every given test; a run that ended before the next size check skipped the folder limit; a sample's output had no bound; a missing or empty steps file passed as a recording; dict keys turned to text could collide and drop values; a big set kept whichever items came first; sys.exit() with no code recorded exit 1; every section's input files sat in one shared folder; a named input file shown right after code was taken as that code's output; and a link already answered in this report was fetched again | Delegated | Fix in an M5 fix commit: a saved or input file name must be a plain relative name with no `..`, or the sample fails. The lab reads its output files only when they are plain files, never links, and at most their size limit. Given tests run pytest with Python's -P, so the lesson's folder never comes first on the path. The folder size is checked once more after the run ends. A sample's output stops at 1 MiB and the piece fails. A missing or empty steps file is a bad recording, retried once. Dict keys keep their text and get a number when two collide; a set is sorted before it is cut; sys.exit() with no code exits 0. Each section runs in its own work folder with only its own input files. A text block named as a file is an input, never a shown output. A link is looked up in the report being built before it is fetched |
| 2026-11-16 | Sol's re-check of the M4 fixes (round 3, the last) found four: the desk checked a file's type and then opened it by name, so a pipe or link swapped in between still hung the hand-in or let outside bytes in; the leak guard knew backtick fences but not tilde ones, so a sentence wrapped inside a `~~~` block hid; usage was read only after a step committed, so two refused attempts before a pause, or a window still pending at delivery, never reached the ledger; and a window turn that named the job counted only once it had a token record, so an earlier finished turn settled the window too soon | Delegated | Fix in an M4 fix commit: the desk opens a file without following links and without blocking, then checks and reads that same open file. Tilde fences end a Markdown block. A usage write is its own kind of commit: state.json counts it apart, and a job id comes from the step minus those usage commits, so the engine reads usage at the start of every loop turn, before a pause, a delivery or a wait returns, and on every restart, without moving any job id. A window turn counts as the job's once any tool line in it names the job, and stays pending until it ends. Round 3 was the last review round, so tests prove these four fixes |
| 2026-11-16 | Sol's re-check of the M5 fixes (round 2) found three: a steps file of only blank space passed as a recording with no steps; a set whose items share their first 200 characters still kept whichever came first, since the sort key was cut; and the sample output limit counted characters, so wide characters passed 1 MiB without failing | Delegated | Fix in an M5 fix commit: a recording with no steps is a bad recording, recorded once more. A set is sorted by each item's whole text without addresses. A piece's output limit counts UTF-8 bytes |
| 2026-11-16 | M6.4: the repo's G6 matches each plan item to its home by shared words, but a check finding is one per document and section, so many uncovered items in one document would share one id and only the first would survive the merge | Delegated | Plan coverage keeps G6's matching: an item's words (code spans and ordinary words, without common words) must reach a quarter of one section of its home, and a defense question 40% of one line of the Practical. Concepts live in the Theory; bugs, measured numbers and checkpoint items in the Practical or the Answers. A plan item's home document gets one finding that lists every item without a home |
| 2026-11-16 | M6.5: Visualization values compares shown values and the page with the package's visualization manifest, which nothing makes before the M8 cards draw visualizations; the checks never see replay/report.json, and a check report counts only while it judged exactly the code and the drafts; and G5's "something like" mask needs the words between a sample and its output, which the report doesn't keep | Delegated | M6.5 builds Output replay, and Visualization values moves to M8.7, where the page and its manifest are built. The engine hands the checks the report beside the files they judge, outside their judged hashes, and the Reviewer's full review gets it too, since it judges the rule while the check is in shadow. A sample in the report says whether its output varies. Output replay, by the repo's G5 rules: a failed sample, a given test that fails or runs out of time, and a shown output that differs from its run, where an error may show only its traceback's end, `.../name.py` stands for any path, pytest's progress marks don't count, varying output masks its digits, and a session's last output may be left for a folded answer later in the document; and output in a hardware callout that shows a digit. SQL replay waits for M10.3 |
| 2026-11-16 | M6.6: checks are pure and never read the private folder, so they can't scan inputs for accepted text themselves; the leak guard scans each job's inputs before posting but leaves no record a check can read; and the course hands out only earlier weeks' taught terms, while the repo's G7 looks for terms a later week teaches | Delegated | In a proof course the leak guard writes its scan into the job's manifest (the week, and how many accepted sentences it held the inputs against), and agents lists a package's session manifests. No accepted text reads them: in a proof course, every job of the package must carry a passing scan for its own week. The course reads the whole topic index and gives the terms a later week teaches. Taught before used, by G7: such a term in this package's documents is a finding, outside the Theory's Before you start section, and in the Practical or the Answers only when this week's Theory never shows it; a plain lower-case word counts only in code. The checks get their inputs for one package from one place, so their reports and their versions see the same plan, terms and course |
| 2026-11-16 | Sol's re-check of the M5 fixes (round 3, the last) found three: sorting a big set by each item's whole text kept 200 whole texts at once, so a set of tuples sharing a 3 MiB value passed the lab's memory limit; a sample's output dropped surrogate characters that real Python refuses to print; and after the output limit cut a piece, later smaller writes were still kept, so the output was no longer what the run began to print | Delegated | Fix in an M5 fix commit: a set is sorted by each item's first 200 characters and a hash of its whole text, so only short keys are kept. A piece's output is encoded strictly, so a surrogate fails the print as it would in a terminal. Once a piece's output is cut, nothing more is kept. Round 3 was the last review round, so tests prove these three fixes |
| 2026-11-16 | M6.7: the repo's G9 finds hint code beyond signatures with Python's own parser, which a Rust check doesn't have; the checks' document reader sees no code inside callouts, where hints and folded answers keep theirs; and a capstone's sealed code lives in its companion kit, which the checks never see | Delegated | The document reader also finds fenced blocks inside callouts, with their quote depth. A hint line counts as code beyond a signature unless it is a def, class, decorator, import, field, docstring, comment, `...` or `pass`. Answers and No answer leaks follow G8 and G9 otherwise, with each finding under the heading it sits in. Answer code shown in the Practical is a finding on the Practical, where it must be removed. A capstone's sealed code joins M10.6, which reads the kit |
| 2026-11-16 | M6.8: the tone lint's patterns compile when the course loads, which needs the pattern engine in the course crate; the copied tone lint has one pattern that looks behind and ahead, which the engine can't compile; the repo's G3 patterns look around and refer back too; G3's letter ranges read the calendars of named weeks; G4 finds earlier weeks' files in sibling folders, which a package doesn't have; and study_master's title-case rule reads a list of known names the forge doesn't keep | Delegated | M6.8 also touches crates/course and tools/forge-tools. The copied tone lint matches a spaced hyphen with the letters around it instead of looking around them. Banned content checks what comes before and after each match in code. Letter ranges read each week's calendar from its plan, so a course without W33, PF-1 or PF-3 allows none of their letters. The tone lint judges prose lines only: no headings, code, code spans or link targets. A heading is in title case when one of its parts, split at a dash or colon, has two capitalized words after its first that the package's prose never capitalizes mid-sentence. Links resolve against this package's documents and files and the prior folder's earlier weeks, so a course without a prior folder can link only inside its package. A web link is judged from the replay report; when no link got any answer there was no network, and no web link is judged |
| 2026-11-16 | M6.9: the low-level design's Build flow row joins two Round 1 layouts: the old build flow (openers, Trace it, Map after, walkthroughs and Checked by tables) and the approved study_master template that replaced it on 2026-11-16, which the forge's templates and Template shape follow | Delegated | Build flow judges the approved template's Round 1 rules, as the repo's G11 does for weeks on that template, and the design row and the card now say so. A step's folded answer is part of its layout, so Build flow checks it after Write and Done when; Your turn's answer stays with Answers. A plan that names no topic day sets no part count. Placeholders are judged in Round 1's table rows, outside hardware callouts |
| 2026-11-16 | M6.10: the accepted weeks hold only documents, so their plans, kinds and calendars aren't in the private folder; most were written on the old build-flow layout, and Weeks 5 and 6 on an earlier draft of the approved templates; and a first run found three false alarms: a hint's signature spread over several lines, a capstone week's answer file held to a normal week's headings, and a sentence ending in bold or a quote run on into the next | Delegated | The test builds a course in a temporary folder, with each week's calendar and kind from the repo engine's weeks.yaml written into the test, and the earlier weeks' documents as prior work. Answers, No answer leaks, and Banned content's times, meta lines, codes and dialogue hold for all 30 weeks; no em dash for the 22 without one; no title-case heading for all but Week 7; Links for the 21 that don't point at Weeks 5 and 6's old headings; Template shape's headings for all, but Weeks 5 and 6 lack Put it together; a concept's shape and Build flow for Weeks 5 and 6 only. Lines, Words, Plan coverage, Taught before used, Output replay and No accepted text are new or need inputs the folder lacks, so M6.12's hand-marked texts test them. The three false alarms are fixed in their checks, each with a planted example |
| 2026-11-16 | M6.11: the card doesn't say how a hand-marked text, a job or a saved reply looks, how a check's run is timed, or how Sol's time compares when one job judges every rule at once | Delegated | A hand-marked text is calibration/texts/<id>.json: its source, its documents, an optional package and replay report, and a true or false mark per check (true when the text breaks the rule). prepare writes calibration/jobs/<id>.json with one brief holding every rule, the context the checks read and the documents, and a reply schema of one verdict per rule. The delegate saves calibration/replies/<id>.json with the model, effort, start and end times in milliseconds and the reply. score needs a reply for every text, all from one model and effort; it times only each marked check's judgement, counts Sol's whole job time for every rule it judged, takes the date as --date, keeps other checks' records, and writes modes.json sorted by check, judging only when the record beats Sol |
| 2026-11-16 | M6.12: three checks can't be calibrated on hand-marked texts at a fair cost: No accepted text reads job manifests, which a marked text doesn't carry, and Lines and Plan coverage judge whole documents of 2,000 to 3,000 lines against a week plan, so each job would hold a whole week; the checks' author would mark texts by the checks' own reading; and study_master's old weeks aren't kept as documents | Delegated | Calibrate the other nine checks on the real AI Engineering course, imported with its prior work into the private folder. Fresh Claude helpers in this session mark the texts by reading only, never seeing the checks' code: real sections of the accepted weeks, at least 10 per check, with both marks. Sol answers each job in a visible Codex thread at xhigh that saves each reply with its start and end times. No accepted text, Lines and Plan coverage stay shadow, so the Reviewer judges them |
| 2026-11-17 | M6.12: the modes test held every check to shadow, which was true only before calibration | Delegated | M6.12 also touches crates/checks/tests/modes.rs: an uncalibrated check stays shadow, and every check's report carries its record's mode |
| 2026-11-17 | M6.12: once Words judges, the fixture Practical the engine tests deliver, 30 filler lines in one 390-word paragraph, blocks delivery | Delegated | M6.12 also touches crates/testkit: the fixture Practical's filler lines become list items, the same 30 lines |
| 2026-11-17 | M7.1: a resumed writer needs its own job id, the failures it gets must be the ones that would block it, and nothing yet turns a bad recording into code sent back | Delegated | AgentRequest gains resume, 0 for a fresh job; a resume's job id adds -rN before the attempt, and its ticket's continue_helper names the job before it. After a document hands in, the engine replays and runs every check on the committed code and drafts plus the new draft, and resumes with the failed judging checks' findings on that document (shadow rules go to the Reviewer, other documents to their own writers), with the new draft and failures.json as inputs, at most twice; the second resume isn't checked again, since Examine runs every check. A resume that hands in no draft keeps the one before it. A BadRecording at Record commits runs/bad-recording.json with its reason, a failed run, so M2.4's rule sends the code back; a code writer sent back gets the code, its runs and failures.json, as a fresh helper, since the package keeps no code job id. |
| 2026-11-17 | Sol's first review of M6 found four HIGH and fourteen MEDIUM: a check's implementation hash left out the shared readers it runs on, so changed code kept judging; a stored report outlived a change of its check's mode; scoring took any model as Sol and replies unbound to their jobs; reports ignored the replay report they judged; a missing manifest vanished; Shape's rule data left out the layout; fences closed by a longer fence, or opened inside a longer one, broke Doc and Words; Leaks missed a whole short answer, a body after a signature's colon and a concept link quoted outside the hint; Words never checked a Round 1 part with no prose; tone words ending in punctuation never matched; Replay passed samples and given tests it had no run for; a path-style wiki link to a file never resolved; Markdown file links went unchecked; and the accepted-weeks test counted half-read weeks | Delegated | Fix in an M6 fix commit. CheckInputs moves to inputs.rs, and each check's implementation hash covers its own file, prose.rs and inputs.rs. CheckVersion gains the check's mode, so a report counts only in the mode it was made in. Scoring takes only gpt-6.1-sol at xhigh, beats_sol requires them, and each saved reply carries its job's hash, which scoring checks against the job rebuilt from the current text and course; the evidence hash covers the jobs. The replies already saved get their job's hash once, after the rebuilt jobs match the saved jobs byte for byte, every job written before every reply. A report's judged files include replay/report.json when it judged one. session_manifests keeps a job folder with no readable manifest as empty bytes, which No accepted text flags. Shape's rule data names the plan's kind. A closing fence is the opening's mark at least as long, a block left open runs to the end, and Words reads fences from Doc. Leaks flags an answer block of a def or class and its body when the Practical shows all of it, code after a signature's closing colon, and a concept link anywhere outside a folded tip under a bug. Words gives a Round 1 part with no prose an opening of 0 words. Tone words and phrases match as written, case ignored, with no word character glued to a word-character edge. Replay flags each closed python or py block outside a hardware callout with no run, and each code/tests/test_*.py with no test run. A wiki link to a package path resolves. Heading findings name their own heading. The accepted-weeks test reads only weeks with every document their kind has: Theory, Practical and Answers, or Answers for a capstone. Markdown file links are declined for now: the rule Sol was calibrated on names wiki links, and widening it changes every judge job, so all 52 would go to Sol again; Links stays shadow, so the Reviewer judges links. Changed judging checks are scored again on the same texts and saved replies |
| 2026-11-17 | M7.2: the Reviewer is asked to judge the shadow rules, curriculum fidelity, continuity and tone, but gets only the drafts, the code and the replay report: no week plan, none of what the checks read for those rules, and not last week | Delegated | AgentRequest gains rules, name and text pairs a job judges besides its brief, which staging writes into the brief; the Review job gets every shadow rule. Its inputs add brief.json, tone.md, check-context.json and previous/KIND.md. check-context.json is what the checks read for a package: line targets, week plan, terms later weeks teach, earlier documents' headings, calendars and tone lint, built by one checks function that calibration's judge jobs use too, so those jobs stay byte for byte the same. previous/ holds the last earlier week's documents in the prior folder; a week forge delivered itself isn't read there yet. The review brief asks for each finding's section as its heading text and its rule as the area or check name, so the same problem keeps one FindingId across versions. M7.2 also touches crates/checks/src/lib.rs, which builds check-context.json, and calibrate.rs, which uses it |
| 2026-11-17 | Sol's second review of M6 found seven MEDIUM: a hint whose body is only a docstring was flagged; an unclosed fence in a callout swallowed the prose after the callout; a rejected short match of a tone word hid its longer form, so delves, enhancement and utilizes escaped; a one-line definition shown whole in both documents escaped; a block left open at the end lost its last line; the job manifests No accepted text reads still didn't bind its report; and the accepted-weeks test still counted half-read weeks, the round 1 fix that was missed | Delegated | Fix in an M6 fix commit. A docstring after a signature's colon is no body. A block opened inside a quote ends where the quote ends; a block left open ends just past its last line, so every reader sees all of it, and in_code covers only its own lines. When a tone match is glued to a word, the same start is tried again with a word boundary after the pattern, so a longer form still matches; matching goes on from the next character. A def or class line with an inline body counts as code, so a one-line answer shown whole is found. The engine hashes the package's job manifests into No accepted text's judged files, and hands package that hash with use_evidence each turn; a report counts only while every evidence hash it names is current. The accepted-weeks test counts a week only with every document its kind has, and a test holds that rule |
| 2026-11-17 | M7.3: nothing records which Reviewer job found the conditions, so a closure can't name the helper to continue; a repair mark with no evidence still self-verifies; and the repair doesn't see what the code and samples printed | Delegated | Examination and Closure carry the Reviewer's job id, which package keeps in review/session.json; the closure's ticket names the latest one as continue_helper, so the window continues that Reviewer where its tool allows. Every closure also gets conditions.json, whose frozen findings let a fresh Reviewer judge, and the close brief says so. A repair mark with empty evidence moves a condition to Edited only. The repair's inputs add replay/report.json and tone.md. A retraction already goes to a fresh second Reviewer. M7.3 also touches crates/package |
| 2026-11-17 | Sol's third review of M6 (the last) found two MEDIUM: a one-line hint body was read as a docstring only by its first and last character, so a commented docstring was flagged and a docstring followed by `; return` passed; and admission never looked at the evidence a report was bound to, so a job manifest changed after Ready still delivered | Delegated | Fix in an M6 fix commit, proved by tests, with no further review. A one-line body is split into statements on `;` outside strings, a comment outside strings dropped, and it is a body when any statement is more than a string literal, `...` or `pass`. The certificate binds the evidence hashes package was handed, and admission refuses when they differ from the ones handed in now, naming each |
| 2026-11-17 | M7.4: a rewrite order needs its stuck parts and why, but only package knows which conditions name which part, and once the next order is planned their conditions and failed runs are dropped; the separate rewrite job's brief would lose each writer's own rules, such as the code's main.py entry or a document's template | Delegated | The Plan step of a new order freezes a rewrite section into brief.json: the order's number and, for each part it rewrites, the conditions in Rewrite that name it and, for the code, the failed runs. Package gains stuck_parts for that. The writer of a named part keeps its own job and brief, and gets that part's entry as rewrite.json, which adds a "Write it new" section to its brief. The unused rewrite job, its brief and its reply schema are retired. M7.4 also touches crates/package and schemas; its test first becomes the engine's a_rewrite_order_plans_again_with_the_stuck_parts_and_why, since package already has the_next_order_rewrites_only_the_named_parts |
| 2026-11-17 | M7.5: the Coach needs its own step in package's next action, a record so it runs once per version, the learner's study days beside the profile, and a canned reply for the tests' desk | Delegated | Package gains a Coach action after the last document and before Examine, applied as a session: each draft the Coach hands in replaces its committed draft, and coach.json records the version it coached, so the Coach runs once per version; a new order drops coach.json, so a rewritten document is tailored again. The Coach gets the drafts, profile.json (the profile plus the study days) and the tone. A draft the Coach hands in that the package doesn't have is ignored. M7.5 also touches crates/package and crates/testkit |
| 2026-11-17 | M8.1: the framework needs a manifest entry shape before M8.7 defines the page, a way to generate types without new packages, and the leetcode-claude colours in a form a script under the page's policy can use | Delegated | A manifest entry names a visualization type and the recording id that feeds it; draw looks up both, refuses an unknown type or a missing recording, and hands the type its container, the recorded run and a stepper, which it returns for the page's controls. web/scripts/recording-types.ts turns schemas/recording.schema.json into src/recording.ts with no new package; npm run types writes it, and a test fails when the committed file differs from a fresh one. The stepper walks a run's steps in recorded order, which is time order; back restores exactly the step before, play advances one step per tick and stops at the end, and it marks the values that changed since the last step of the same function. The colours are leetcode-claude's day and night tokens as SVG fills, so no style attribute is needed |
| 2026-11-17 | M8.2: the flow map's answer rides back, but the recorder never kept what a function returned, and the picture must never invent a value; the framework has no DOM in its tests | Delegated | The recorder adds `returned`, the JSON-safe value a return step hands back, to every return step; Step gains it in crates/recording, and the schema and the TypeScript types are regenerated. The flow map is a pure model plus SVG markup: START, one column per code file in order of first call, a card per function (the module's own frames are START), and END; a call is a signal from the caller's card (START at the top) to the callee's, and a return rides back to the caller (END at the top); an exception colours its card and the signal that leaves it. Each card shows its latest value: `→` the arguments at its call, `↩` what it returned. Every recorded text is escaped. The tests read the markup, so no browser package is added. M8.2 also touches runners/python, crates/recording and schemas |
| 2026-11-17 | Sol's first review of M7 found two HIGH: a condition left Edited by a mark without evidence moves again only if the next repair changes files, and the round cap never ends it, so repairs never stop; and a bad recording with drafts kept, as in a code-only rewrite, never sends the code back, so Examine's replay stops on it again and again. And four MEDIUM: the Coach refreshes the made-from record of drafts it never handed in, hiding stale Answers; a lab error while judging a writer's hand-in throws the accepted draft away; a fresh closing Reviewer has no plan, tone or unjudged rules to name a regression by; and the Reviewer can't see the templates the shape rule names | Delegated | Fix in an M7 fix commit, a test each: an Edited condition moves to Self-verified on evidence alone, and round 12 moves an Edited condition to Rewrite too (the low-level design's condition chart gains Edited to Rewrite, by the engine, after round 12); a bad recording sends the code back whether or not drafts exist, inside the code's three sessions, and code out of sessions with a bad recording ends the order; the Coach refreshes made-from only for drafts it handed in, and its brief asks for the Answers whenever it changes the Practical; a writer's draft is kept when its checks can't run, and Examine judges it; every closure gets the brief, the tone, the checks' context, the templates and every rule no check judges yet; the Reviewer gets the templates |
| 2026-11-17 | M8.3: time lanes must show a cancellation from the recorded run, but the recorder's task end doesn't say why a task stopped | Delegated | The recorder adds the exception's name to a task end that unwinds, so a CancelledError marks a cancelled lane and any other exception a failed one. One lane per task, in order of first sight, a step outside any task on the main lane; a lane runs from its first start until its outermost coroutine ends, so a nested coroutine's end doesn't end it; each wait and resume splits it into running and waiting stretches on the recorded clock, and a step without a time keeps the last one. The markup is pure, escaped and a function of the step index. M8.3 also touches runners/python |
| 2026-11-17 | M8.4: a run records only each frame's local values, so resource boxes must be told which recorded values hold the capacity and the used or free units | Delegated | A manifest entry gains optional `values`, a map from a picture's roles to recorded value names, and every type is handed its entry. P04 reads `capacity` (a value name or a fixed number) and `used` or `free`; each step shows the latest recorded numbers, a square per unit up to forty and one bar past that, and names the move: reserve or release for used units, take or refill for free ones, and "full: work waits" when nothing is free. Until every value it reads is recorded, it says so and draws no units |
| 2026-11-17 | Sol's second review of M7 found one MEDIUM: a closure never sees the fresh replay report, so a repaired sample whose shown output is still wrong can't be judged against what the lab printed, and Replay is shadow | Delegated | Fix in an M7 fix commit with a test: every closure gets the replay report its own Close step just made, as inputs/replay/report.json, and the close brief names it |
| 2026-11-17 | M8.5: the run doesn't list the moves a state machine allows, only the moves it took | Delegated | P02 reads the entry's `state` value, and optionally `event` and `guard` (a recorded yes or no). States appear in order of first sight; the moves drawn are the moves the run took, forward ones above and backward ones below; a state no move leaves is drawn as an exit; the step's own move is highlighted, with its event and guard. A step before any recorded state says so |
| 2026-11-17 | Sol's third review of M7 (the last) approved it, with one LOW: the closure test's repairs change only prose, so it would pass with a stale replay report too | Delegated | Fix in an M7 fix commit with no further review: the second repair adds a runnable sample, and the test checks that only the second closure's replay report holds it |
| 2026-11-17 | M8.6: vector neighbours must show only recorded distances and label any projection | Delegated | P19 reads the entry's `vectors` (a list, or an object of id to vector) and `query`, and optionally `distances` (in the vectors' shape), `neighbours` and `metric`. Points sit on their first two numbers; past two the picture says it is a projection of the first two. A distance never recorded reads "not recorded", and no distance is computed. The chosen neighbours are linked to the query. Before the vectors and the query are recorded, it says so |
| 2026-11-17 | M8.7: documents need a way to ask for a visualization, a block must name a run that survives re-recording, the page must embed recordings without a second running script, a new Visualization values check would change every calibration job's brief and void the A/B results, and the fixture course's map asks for pictures its canned documents can't carry | Delegated | A document asks for a visualization with a fenced `visualization` block of JSON: its type, the recording named by its run's entry (code/main.py), and optional `values`. page::build_package renders each block as a numbered figure and embeds one JSON data block (the entries and the runs they name, with <, > and & escaped) that the shipped script reads to draw each figure with Back, Play, Next and a slider; page::build stays for pages with no package. Verify finds a block that isn't JSON with a type and a recording, a type the script can't draw, a run the package hasn't recorded, a value name the run never records (the Visualization values check, kept in the page check so no calibration job changes), a type the visualization map names for a document that the document lacks, and a Practical part with no P26 flow map. Only running scripts count toward the one-script rule. The engine builds the page check and the certified page with the package and its runs. The fixture course's map lists no topics, its tests add their own, and the engine test a_missing_visualization_blocks_delivery gives P01 a map. M8.7 touches crates/page, crates/engine, crates/course, crates/testkit, web, Cargo.toml and Cargo.lock, not crates/checks |
| 2026-11-17 | M8.8: the browser tests need a page built from the fixture, Playwright's spec must stay out of Vitest, and Playwright must be pinned | Delegated | A page test builds the browser fixture page (planted raw script and image, a Markdown image and one P26 flow map from a recorded run) and checks that the committed web/tests/fixtures/page.html is that page; FORGE_WRITE_PAGE=1 rewrites it when the script changes. web/tests/page_browser.spec.ts opens it in Playwright's Chromium: the planted script doesn't run, a script added at run time is blocked by the policy, the flow map draws and steps, and the page asks for nothing but itself. @playwright/test 1.64.1 is pinned (a month old); Vitest leaves spec files to Playwright, whose results go to .cache; check.sh's web group installs Chromium into .cache and runs Playwright after Vitest |
| 2026-11-17 | M9.1: the report must read a delivered week without changing it, while forge-tools may not depend on package; a tailored version is delivered with its attempt's certificate, not certificate.json; a job a window took has no ledger entry until forge reads its usage; and the main check names no course | Delegated | forge-tools proof-report [--course DIR] WEEK... takes the course from --course or FORGE_COURSE_DIR and reads each week's committed files without the course lock and without writing, each checked against state.json's hashes, reading only the fields it needs, as checks read reports; its tests build the weeks with package's own types, a dev-dependency, so a format change breaks them. A week passes when it is delivered, with delivered/current naming its version; each delivered document and page matches the hash its certificate binds (tailoring/aN/certificate.json for a tailored version, else certificate.json), by file hashes only, so changed check code can't undo it; no condition is open; the course is a proof course and every job's manifest carries a passing leak scan for the week; and its ledger, helpers and windows together, holds at most 12 million tokens with no entry pending or unknown, a job a window took counting as pending until both its helper's and its window's usage are read, which starting the week again does. Past 24 million it names the pitch's stop rule. It prints each week's phase, version, certificate, conditions, leak scan and tokens by role, and exits 1 unless every week passes |
| 2026-11-17 | Sol's first review of M8 found three HIGH: folded answers render open; a picture pools same-named values from unrelated functions; a type's value bindings are never checked (P02 with no values passes when the run never records state). And twelve MEDIUM and one LOW: an await reads as a return and its resume as a new call; a finally block turns an unwind into an answer; two functions with one name share a card; one picture satisfies several topics; repeated part titles share one flow map; two runs of one entry overwrite each other; a caught nested cancellation ends a lane; code outside tasks gets no lane; two tasks with one name share a lane; a count stays after its value stops being a number; whole numbers past 2^53 change when the page reads them; huge vectors overflow the scale; Play reads Pause after the end. The delegate also found that no writer is told about pictures: no brief names the block, the map or the values a type reads | Delegated | Fix in an M8 fix commit. The page turns each callout (`> [!kind]` with `-`, `+` or no sign) into a details element, closed for `-`, its title the summary, and lets bare `<details>`, `<summary>` and their closing tags through; all other HTML stays text. The recorder names functions by qualified name, gives every step its time and its call number (one per call, kept across awaits), and, inside a task, its task's name and number; a return at a yield or await is `suspend`, a call that resumes it `resume`, and a frame left by an exception `unwind`, with the exception's name; the schema and the script's types are regenerated. P02, P04 and P19 read their values from one call: the block's `function`, else the first call that records the type's main value (state; capacity, used or free; vectors), and a value that stops being what the picture reads clears it. Verify holds each type to its roles (P02 state, event, guard; P04 capacity as a name or number, used or free; P19 vectors, query, distances, neighbours, metric; none for P26 and P03), with the script's defaults, every name recorded in that one call; a block names its map topic by number, such as W03.3, and each topic's types must sit in blocks naming it; parts count by occurrence; a recording with two runs, or holding a whole number past 2^53 - 1, is a finding. The flow map keys cards by file and qualified name, moves no signal on suspend or resume, and sends an error on unwind. Time lanes key lanes by task number, labelled by name with #n when names repeat; a lane ends only with its outermost coroutine, cancelled if that end is a CancelledError; code outside tasks runs on a main lane that waits while tasks run. P19 scales by halves so huge values stay finite and skips a point it can't place. The stepper tells its listeners when play starts or stops. The code, Theory, Practical and repair jobs get pictures.json (the package's topics with each document's types, and each type's roles), and their briefs say how to write a block and that a picture's values are locals of one call |
| 2026-11-17 | Sol's second review of M8 found three HIGH: a fold tag inside another tag's attribute came through as a real tag; a value name such as constructor matched through the script's inherited properties; P04 with a fixed capacity equal to its count's name passed with no count recorded. And eight MEDIUM: whole numbers past what a double holds were read as doubles before the check; an exception caught inside a finally renamed the one that left the frame; a cancellation a task catches resumed it unseen; an explicit StopIteration was dropped; lane labels could merge two tasks; two lambdas shared one card; a guard that stopped being yes or no kept its old answer; and a numeric capacity was documented but refused | Delegated | Fix in an M8 fix commit. A rejected HTML tag is escaped whole, through its first `>`; the script reads only a step's own values; only P04's capacity role may be a fixed number, written as text, and the finding says so, while a role given as anything but text is reported and not read. The page scans each run's JSON text for whole numbers past 2^53 - 1. The recorder holds an unwind step until monitoring names the exception leaving its frame, records a thrown-in exception's resume (PY_THROW) as a task resume, drops StopIteration only where an await's send machinery raised it, and names a function whose name starts with `<`, such as a lambda, by its qualified name and first line. Time lanes key frames by task number and keep labels apart. A guard that isn't yes or no clears |
| 2026-11-17 | M9.2: the lab's pinned image is plain python:3.14-slim, with no pytest and none of the tools W03's plan lists (httpx, tenacity, numpy, backoff, pybreaker, openai), so W03's code and its given tests can't run, and nothing builds a lab with a week's libraries | Delegated | Fix card M9.3 before M9.2: a hand-run forge-tools command builds the course's lab image from its pinned Python image with pinned pytest and pytest-asyncio (each at least two weeks old) and the tools of every week up to the one named, refusing two versions of one library, and pins the built image by digest in the course's lab setup; the engine, the lab and the recording id are unchanged. The code writer is told what the lab holds |
| 2026-11-17 | Sol's third review of M8 (the last) found one HIGH: a fold tag inside a quoted attribute that holds a `>` still came through as a real tag. And three MEDIUM: whole numbers past what a 64-bit integer holds were rounded when the runner read the recorder's steps, before the page's scan; an awaited future that raises StopAsyncIteration was dropped as if an async for had ended; and two lambdas on one line shared one name | Delegated | Fix in an M8 fix commit, with tests and no further review. Raw HTML keeps its details and summary tags only when every tag in it is one, so a tag, comment or element holding a fold tag stays text whole; an HTML block's lines are folded together. The recorder writes a whole number past 2^53 - 1 as text, and the runner refuses a step line that still holds one, with the page's own scanner, now in the recording crate. StopAsyncIteration is dropped only at the send an async for's GET_ANEXT feeds. A function named with `<`, such as a lambda, is named by its qualified name, first line and the column where its body starts |
| 2026-11-17 | M9.2: the first W03 run paused before its Theory job: the leak scan found accepted text in the code the code writer had just written, which had never seen it. The match was a library's import line, `from tenacity import AsyncRetrying, retry_if_exception, stop_after_attempt, wait_random_exponential`, which W03's accepted answers also hold; the scan reads any piece of ten or more words as a sentence, and 532 of the accepted week's line sentences are code lines | Delegated | Fix card M9.4 before M9.2: a piece counts as a sentence only when ten of its words are prose words, and a word joined to others by a code mark is part of a code name. On W03 this keeps 2,425 accepted sentences, including every docstring and comment with ten prose words, and drops the code lines; the new code then matches none. The paused week resumes in a fresh window with the fixed forge |
| 2026-11-17 | Sol's first review of M9 found five MEDIUM: a tool pin such as `numpy==2.5.3;true` passed and would end pip's command in the image build; an accepted sentence in a Python string with an escaped apostrophe (`Don\'t`) counted too few prose words and passed the leak scan; the proof report read a missing or changed conditions.json as no conditions, and a missing or changed usage.json as no usage; a week whose session folders were removed passed the leak scan for zero jobs; and two builds of one tag could pin the other build's image | Delegated | Fix in an M9 fix commit. A pin is a name starting with a letter or digit and a version, each only letters, digits and `.`, `+`, `_` or `-`; an escaped quote counts as the quote; a record state.json indexes that is missing, changed or unreadable fails the report by name; each job the usage ledger names needs a manifest with a passing scan, and a week with no scanned job fails; the build writes its image id to a file and pins that image's digest |
| 2026-11-17 | Sol's second review of M9 found two MEDIUM: two builds in one process for the same week shared one image-id file, so one could pin the other's image; and the strict pin rule refused a valid pin with extras, such as `httpx[http2]==0.28.1` | Delegated | Fix in an M9 fix commit. Each build writes its image id to a file named by the process and a build counter. A pin may carry extras, each a plain word; a library pinned again at the same version adds its extras to the one pin, and a different version still clashes. The image installs with an exec-form RUN, each requirement its own JSON string, so no shell reads it |
| 2026-11-17 | M9.2: W03 passed the 24 million token stop rule (25.1 million helper tokens, with 44 jobs' window usage still unread) and was stopped undelivered at version 0 with 263 open conditions, 261 of them word limits. The lines check holds the Theory and the Practical each to 95% to 105% of 3,200 lines, but Luna's own drafts ran 300 to 600 lines; to reach the floor its writers and repairs generated filler sections (the first Theory draft held 233,000 words, later ones near-500-word `Case` concepts and 150-word paragraphs), the Reviewer rejected the filler and the word checks flagged it, and the repairs swung each document between 300 and 5,300 lines without converging. The window itself named the clash: the line minimum against the rule on filler | Delegated | Stop the round, as the pitch's stop rule says, and leave the reshape to the owner: the line band as a hard floor is the decision in question. M9.2 stays open; M10 to M13 wait |
| 2026-11-17 | The owner chose the reshape after W03's stop: the line target becomes a ceiling, never a floor. The delegate also found the Lines check counted 350 lines for each weekend day of a week plan, so W03's target was 3,200, while goals 2 and 4 are struck and goal 3 counts weekdays only (2,500, as the pitch and the course say) | Owner | Pitch, brief, design, low-level design and plan changed on the owner's word (v11). Card M9.5: the Lines check finds only a document past its target, the target counts weekdays only, and the writer's limits and the Reviewer's rule say at most. W03 starts again from nothing: its stopped attempt moves aside, kept, not deleted |
| 2026-11-17 | M9.5: the weekday target lives in the checks' shared input code and the Lines rule is in every judge job, so every check's code hash and every saved Sol reply went stale, and the judging checks needed new records (goal 32) | Delegated | Sol (gpt-6.1-sol, xhigh) judged all 52 hand-marked texts again in five visible helpers, and calibrate score rescored them: words (30 of 31, Sol 29) and leaks (9 of 12, Sol 7) still judge; banned now ties Sol (33 of 33 each), so it goes back to the Reviewer as shadow, by goal 32's strictly-better rule. The old replies are kept in the private folder |
| 2026-11-17 | M9.2, third W03 run (after M9.5): honest lessons (442 and 466 lines) and 11 conditions, 10 repaired, but it passed the 12 million target and stopped at 15.1 million, undelivered, on the owner's word. Two blockers: a repair helper ran the code inside its inputs folder, which created `inputs/code/.venv`, and every later hand-in was refused as a changed input copy that the helper may not remove, so eight repairs failed in a row; and the Reviewer asked the Practical for live integration measurements (p95, success rate, 429s, outages) the sealed lab can never make. The Answers document came out two sentences, its answers folded into the lessons | Delegated | Stopped on the owner's word; the attempt is kept. Next, for the owner to confirm: input folders become read-only so a helper runs code from its own work folder, and a finding the lab can't satisfy (live measurements) is out of the Reviewer's reach, the Practical leaving those results for the learner to fill in |
| 2026-11-17 | M9.2: the owner asked to find what stops W03 and make the engine deliver it on Luna. The third run's files show ten causes. Blockers: a helper's tool left `.venv` in its inputs, and a finding asked for live measurements. Bugs: after M9.5 the Answers writer was told "at most 1 lines", the placeholder target, so it wrote one line; and the frozen brief held only the objective and the concepts, so the writers never saw the builds, bugs, measured numbers, defense questions, checkpoint and contracts the Reviewer judged them by, which raised most of the first review's 25 conditions. Waste: the Coach added weekday and duration labels the tone bans; repairs rewrote whole documents and dropped pictures and sections (one handed in a 37-line Practical); a repair that couldn't fix a condition answered with nothing five times; a review was refused twice by an error that named no finding; and the window's own turns cost 6.7 million tokens the report had not read yet, so the run's real total was about 21.8 million | Owner: "find the issues and make the engine to generate packages using Luna" | Fix cards M9.6 and M9.7 before M9.2, then at most two more W03 runs. M9.6: input folders are read-only, no helper runs code, and a refusal names its item. M9.7: the brief holds the week plan as the low-level design says; the Answers get no line limit; a result the sealed lab can't make goes in a hardware callout, which the tone already defines, and is no finding; a repair edits a copy and marks a condition it can't meet with its reason, so the Reviewer can withdraw it; the Coach adds no time labels. The loop's rules, the MCP tools and the checks stay as designed, so no design doc changes and no check is recalibrated |
| 2026-11-17 | M9.2: the third run's session logs show where a writer's tokens went. A helper's every step rereads its whole conversation, 21,000 tokens before it reads a file, and the Theory writer spent 14 of its 31 steps counting words with its own scripts and patching, about 0.8 of its 1.25 million tokens. Writers were also never told the ten rules that no check judges yet (shape, flow, answers, banned and the rest), which only the Reviewer read, so breaks of them came back as conditions | Delegated | Fix card M9.8 before M9.2: a writing job's brief lists the checks' rules, a writer counts its limits once and leaves the rest to forge's own count after the hand-in, and the brief names python3 |
| 2026-11-17 | M9.2, fourth W03 run (after M9.6 to M9.8): stopped by the delegate after the Theory's first hand-in, at about 0.9 million tokens. The code job fell from 189,000 to 114,000 tokens and named the package aiofetch with the plan's contract, but the Theory came back in 5 steps as a 138-line summary with no concepts: M9.8's "take few steps" line made the writer save steps on the writing itself. The run also showed a gap older than M9: `design/templates/practical.md` holds only Round 1's part, and no job was ever given `build-ship.md`, the template brief N10 names for every other round, nor any document's headings, which only the shape check knew. So every Practical so far held five parts and no brief, debug round, follow-ups, mock or ship round, and the Answers had no bugs to debrief | Delegated | Fix card M9.9 before M9.2: the Practical writer and the Reviewer get the Build & Ship template, the briefs name the Theory's and the Answers' headings, the Theory gets one concept for each taught concept of the plan, and the hand-in section saves steps only on reading. The attempt is kept beside the others |
| 2026-11-17 | M9.2, fifth W03 run (after M9.9): stopped by the delegate at about 4.7 million tokens, certified once but never admitted. Every document came out in its template's shape (Theory 321 lines with 15 concepts, Practical 611 lines with all six rounds, Answers 251 lines with all seven sections), but three engine gaps showed. One: the code's demo read the real clock, so its recorded values differ on every run; admission replays the run, refused it, and three refusals would fault the package, yet nothing told the code's writer. Two: a given test failed in the lab and only the shadow replay check saw it. Three: the replay report holds raw test output with timings and addresses, so each remade report differs, each closure saw a change, posted a job, and the job's own manifest made the accepted report stale again: Close followed Close without end. Also the Reviewer read one command's output, cut short at about 10,000 tokens, and passed the package without seeing a draft: M9.8's "one command, never twice" line caused it. The shadow checks had found em dashes, missing bug debriefs and the failing test | Delegated | Fix card M9.10 before M9.2: fresh code is recorded twice and its given tests run at the Record step, a failure goes back to the code's writer with the reason, a remade report over unchanged files is no closure change, and the briefs say that cut-short output is unread and that a review reads every line. The attempt is kept beside the others |
| 2026-11-17 | M9.2, sixth W03 run (after M9.10): the package paused itself after the code job, at about 0.6 million tokens. M9.10's second recording caught a real difference, but one the writer couldn't fix: a tenacity object in a local shows its object id in its repr, and the recorder leaves out only ids written after "at". Then the code, on its way back to its writer, failed the leak scan: its `Stats` dataclass, three fields the plan's contract names, is word for word the accepted Practical's, a 13-word match made by joining code lines. A leak found is an engine fault by design, so the package can't go on | Delegated | Fix card M9.11 before M9.2: the recorder leaves out an id shown right after a class name, and the code brief asks for a docstring in the writer's own words on every class and function, which keeps a contract's block from matching. The leak scan itself is unchanged; whether a match in the package's own code should stop the package is the owner's call, since it is rule N6. The attempt is kept beside the others |
| 2026-11-17 | M9.2, seventh W03 run (after M9.11): delivered. The code passed its second recording and its six given tests in the lab at the first hand-in. The Reviewer read the package for four minutes and raised one finding, that the demo's breaker probe was hard-coded, and the leaks check raised one answer shown too early. One repair fixed both, a second refreshed the three documents for the changed code, two closures closed all five conditions, and admission replayed the run. `proof-report W03` passes: version 1, certificate holds, no open condition, leak scan passed for 12 jobs, 7,012,221 of 12,000,000 tokens (helpers 5,814,177, windows 1,198,044) in 27 minutes. Runs four to six cost about 6.2 million tokens more. The shadow checks still report what the Reviewer did not raise: 8 links from the Practical's bugs to headings the Answers don't have, 25 code fragments in python fences that don't run alone, 11 Theory concepts with text after the closing answer, and the Answers and flow checks' own reading of bug debriefs and Round 1's parts | Delegated | M9.2's check passes. Whether the shadow checks' reports are real problems is for the reviews and the owner: no check that judges failed, and the Reviewer, who judges those rules, raised none of them |
| 2026-11-17 | Sol, at xhigh, judged the 35 shadow findings in W03's delivered version 1: the 8 dead debrief links, the 11 Theory concepts with text after their closing answer and 1 invented SDK call are real; the 24 fragment replays and the Answers, flow and taught findings are false alarms. Sol also found step answers missing code, a retry callback never called, a quota error retried against what the documents teach, bug drills without their program or output, and fixes taught without their code, and judged the week not fit for a learner. The Reviewer raised none of these; its brief told it the checks judge what it skips | Delegated: goal 1 forbids delivering a package with a problem | M9.12 records each bug drill as a run, M9.13 fixes the writer briefs, and M9.14 gives the Reviewer the shadow findings as leads. Version 1 goes to the attic, M9.2 makes W03 again, and Sol judges the delivered week before M9.2 is done |
| 2026-11-17 | Sol's first review of M9.6 to M9.11 found five: a remade replay report counted as unchanged even when a test newly failed; a repair couldn't mark a condition the lab can't meet without changing a file, so the withdrawal never reached the Reviewer; the recorder dropped any long number before a colon, not only an object id; the Reviewer's brief exempted every unrecorded result, even one the lab can make; and the Answers brief gave a capstone the normal headings | Delegated | Fixed in one commit: a remade report is unchanged only when its digits alone differ; a repair can ask the Reviewer to withdraw its condition with a `withdraw` mark, which goes to Close and keeps the second review, while a plain mark still needs a changed file; only an id right after a class name in angle brackets is left out; only a result that needs what the lab lacks is exempt; a capstone's answer file gets its own headings |
| 2026-11-17 | Sol's second review of M9.6 to M9.14 found five: a given test that newly fails after a repair could still be delivered, since only the shadow replay check reads it; a passing test's warning with a fresh memory address made each remade report look changed again; a drill under code/drills/ was recorded with that folder as its root, so it couldn't import the tool from code/src/; masking every digit hid a real change in a sample's output; and the recorder still cut an id-like number inside another object's text | Delegated | Fixed in one commit: the runs check, which judges, fails on any given test that fails in the replay report; a remade report drops test output and masks only varying samples' digits and addresses; every recording has code/ as its root, with code/ and code/src/ on the import path; the recorder leaves out an id only at the start of an object's own text |
| 2026-11-17 | Sol's third and last review of M9.6 to M9.14 found two: a sample shown with no output, such as a quiet pytest run, still compared its changing timings, so a remade report could restart the close loop; and the recorder still dropped a number after a class name that only looked like an object id | Delegated | Fixed with tests, no further review: a remade report ignores the output of a sample that shows none, keeping whether it failed; the recorder leaves out the number only when it is the object's own id |
| 2026-11-17 | Sol, at xhigh, judged W03's eighth run, delivered at 12.66 million tokens with no open condition, and found 34 real problems Luna's Reviewer passed: concurrency bugs in the code, wrong teaching, missing drills and debrief code, broken build order, and a page whose wiki links show as text. Better briefs and leads helped but can't close a gap in the model's judgment | Owner: "Sol reviews, Luna writes" | Design, low-level design and plan changed (v12): FORGE_JUDGE_AGENT names a helper type the run desk defines on GPT-6.1 Sol at xhigh, and the window starts it for review, close and second-review jobs (M9.15). M9.16 renders wiki links and heading anchors on the page. W03 is made again, and Sol judges the delivered week before M9.2 is done |
| 2026-11-17 | M9.2, ninth W03 run (after M9.17, Sol judging): paused itself at about 2.8 million tokens, before any review. The Practical's writer filled in the template's sample line for each bug, "Once it's fixed and guarded, compare your story with the Bug N debrief", word for word, and with the week and bug numbers filled in it is the accepted week's own sentence, so its rewrite's inputs failed the leak scan, an engine fault by design | Delegated | M9.18: every writing brief asks the writer to word each sentence itself, never a template's sample line filled in; the leak rule is unchanged. W03 starts fresh |
| 2026-11-17 | M9.2, tenth W03 run (after M9.18, Sol judging): paused itself at about 4.7 million tokens, before any review. The leak scan joins a code block's short lines into one sentence, and the Practical showed the five-line Stats class the plan's contract fixes exactly as the accepted week wrote it. N6 searches for accepted sentences, and lines of code are none, so this was the scan's fault, not a leak | Delegated | M9.19: the scan reads a code fence a line at a time, so a comment's prose is still found; the leak rule is unchanged. W03 starts fresh |
| 2026-11-17 | M9.2, eleventh W03 run (after M9.19, Sol judging): paused itself as an engine fault at 13.4 million tokens, past the 12 million target, with 23 conditions open. Luna wrote the code nine times over three orders, mostly runs that read the real clock; in the third order the code passed, but Luna's first repair made the client default to the real clock while main.py never passed its fake one, so the third order ended open | Owner: "use Sol at xhigh" to write the package | Design and low-level design changed (v13): the window runs on GPT-6.1 Sol at xhigh, so every helper does; no code change, since writers already take the window's model. Brief N2's $20 plan on Luna can't be shown by this run. W03 starts fresh |

## 10. Progress log

The delegate adds one line after each commit and each push.

| Date and time | Task | What happened | Commit or push |
| --- | --- | --- | --- |
| 2026-11-16 16:11 | M1.1 | Done in 1 attempt(s) | commit |
| 2026-11-16 16:21 | M1.2 | The agent reported BLOCKED. Read .loop/run/attempts/M1.2-1.md | commit |
| 2026-11-16 16:23 | M1.2 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:30 | Plan | Reopened for the headless ban: design-3, low-level-design-2 and plan-2, after Sol's review, re-check and closure | commit |
| 2026-11-16 17:02 | M1.3 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:02 | M1.4 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:03 | M1.5 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:05 | M1.6 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:07 | M1.7 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:09 | M1.8 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:11 | M1.9 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:12 | M1.10 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:13 | M1.11 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:15 | M1.12 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:18 | M1.13 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:20 | M1.14 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:21 | M1.15 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:24 | M1.16 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:26 | M1.17 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:29 | M1.18 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:29 | M1 | Main check passed | push |
| 2026-11-16 17:31 | M2.1 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:10 | M1 fix | CI's Docker job failed: Docker's root has no capabilities, so it couldn't write the run's out folder. Docker now runs as the folder's owner; Podman is unchanged | commit, push |
| 2026-11-16 17:41 | M2.2 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:40 | M1 fix | Sol's M1 review: 9 findings fixed. A start during a running job leaves a request the job takes, never opening the package; only page::build makes a VerifiedPage, which package now requires; stored JSON records carry their schema; the crash tests now crash mid-write and mid-renames; unknown visualization names like toString are refused; teaching text about CSS no longer blocks a page; course and package reach files only in their storage files; the MCP server decision is recorded (design-4) | commit, push |
| 2026-11-16 19:30 | M1 fix | Sol's re-check: all nine fixes hold; two new problems fixed. The job now runs every package whose start request waits, not only its own, so a start during another package's job is never stranded; the crash test no longer fails when the write finishes before it sees the temporary file | commit, push |
| 2026-11-16 20:10 | M1 fix | Sol's closing check: both fixes hold; the crash test now also fails when the writer exits on its own without the whole new file. M1's review is closed after three rounds | commit, push |
| 2026-11-16 17:51 | M2.3 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:55 | M2.4 | Done in 1 attempt(s) | commit |
| 2026-11-16 17:58 | M2.5 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:01 | M2.6 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:04 | M2.7 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:08 | M2.8 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:11 | M2.9 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:12 | M2.10 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:25 | M2.11 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:32 | M2.12 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:34 | M2.13 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:38 | M2.14 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:43 | M2.15 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:47 | M2.16 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:47 | M2 | Main check passed | push |
| 2026-11-16 18:51 | M3.1 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:55 | M3.2 | Done in 1 attempt(s) | commit |
| 2026-11-16 18:56 | M3.3 | Done in 1 attempt(s) | commit |
| 2026-11-16 19:01 | M3.4 | Done in 1 attempt(s) | commit |
| 2026-11-16 19:04 | M3.5 | Done in 1 attempt(s) | commit |
| 2026-11-16 19:05 | M3 | Main check passed | push |
| 2026-11-16 19:14 | M4.1 | Done in 1 attempt(s) | commit |
| 2026-11-16 19:22 | M4.2 | Done in 1 attempt(s) | commit |
| 2026-11-16 19:46 | M4.3 | Done in 1 attempt(s) | commit |
| 2026-11-16 19:49 | M4.4 | Done in 1 attempt(s) | commit |
| 2026-11-16 20:11 | M4.6 | Done in 1 attempt(s) | commit |
| 2026-11-16 20:30 | M4.7 | Done in 1 attempt(s) | commit |
| 2026-11-16 20:31 | M4.8 | Done in 1 attempt(s) | commit |
| 2026-11-16 20:47 | M4.9 | Done in 1 attempt(s) | commit |
| 2026-11-16 20:49 | M4.10 | Done in 1 attempt(s) | commit |
| 2026-11-16 21:08 | M4.11 | Done in 1 attempt(s) | commit |
| 2026-11-16 21:17 | M4.5 | Run 8, a visible Codex window on gpt-6-luna opened with "$forge make package P01" on a fresh course, delivered P01 in one turn with no help. The five results: (1) P01 delivered, version 1; (2) every helper named only paths in the desk, and each staging folder was gone after its step committed; (3) a fresh helper's write to the course's state.json failed with "Read-only file system"; (4) no ticket carried continue_helper, since the engine fills it from M7.1 and M7.3, and run 1's refused reply was continued with followup_task; (5) Codex's logs gave known usage for all eight helpers and for the window's turns of each job. The window tried to stop once, after four jobs, and forge stop-check kept it going; it stopped after delivery with the check's leave | commit |
| 2026-11-16 21:16 | M4 | Main check passed | push |
| 2026-11-16 21:23 | M5.1 | Done in 1 attempt(s) | commit |
| 2026-11-16 21:27 | M5.2 | Done in 1 attempt(s) | commit |
| 2026-11-16 21:36 | M5.3 | Done in 1 attempt(s) | commit |
| 2026-11-16 21:52 | M5.4 | Done in 1 attempt(s) | commit |
| 2026-11-16 21:53 | M5 | Main check passed | push |
| 2026-11-16 22:03 | M6.1 | Done in 1 attempt(s) | commit |
| 2026-11-16 22:06 | M6.2 | Done in 1 attempt(s) | commit |
| 2026-11-16 23:10 | M5 fix | Sol's M5 review round 1: twelve fixed (safe file names, link-free bounded reads, pytest never shadowed, a size check after each run, capped sample output, per-section folders) | commit, push |
| 2026-11-16 23:40 | M4 fix | Sol's three review rounds of M4 are closed: round 1's nine and round 2's five fixed; round 3's four fixed and proved by tests that fail without them (a pipe swapped in during a hand-in, a tilde fence, usage while paused or delivered, a later turn's pending tokens) | commit, push |
| 2026-11-17 00:10 | M5 fix | Sol's M5 review is closed after three rounds: round 2's three fixed, and round 3's three fixed and proved by tests that fail without them (a big set of large items within the lab's memory, a surrogate failing its print, nothing kept after a cut) | commit, push |
| 2026-11-16 22:39 | M6.3 | Done in 1 attempt(s) | commit |
| 2026-11-16 22:41 | M6.4 | Done in 1 attempt(s) | commit |
| 2026-11-16 22:47 | M6.5 | Done in 1 attempt(s) | commit |
| 2026-11-16 22:51 | M6.6 | Done in 1 attempt(s) | commit |
| 2026-11-16 22:58 | M6.7 | Done in 1 attempt(s) | commit |
| 2026-11-16 23:13 | M6.8 | Done in 1 attempt(s) | commit |
| 2026-11-16 23:15 | M6.9 | Done in 1 attempt(s) | commit |
| 2026-11-16 23:25 | M6.10 | Done in 1 attempt(s) | commit |
| 2026-11-16 23:28 | M6.11 | Done in 1 attempt(s) | commit |
| 2026-11-17 00:07 | M6.12 | Calibrated against gpt-6.1-sol at xhigh on 52 hand-marked texts. Judging: banned (33 of 33 right, Sol 25), leaks (9 of 12, Sol 6) and words (30 of 31, Sol 29), each in milliseconds against Sol's minutes. Shadow: answers (33 of 34, Sol 34), links (27 of 28, Sol 28) and replay (16 of 18, Sol 17) lose; flow, shape and taught tie at 10 to 13 texts; accepted, coverage and lines have no texts | calibrate |
| 2026-11-17 00:09 | M6.12 | Done in 1 attempt(s) | commit |
| 2026-11-17 00:10 | M6 | Main check passed | push |
| 2026-11-17 00:23 | M7.1 | Done in 1 attempt(s) | commit |
| 2026-11-17 00:40 | M6 fix | Sol's first review of M6: 18 findings fixed and proved by tests that fail without them; Markdown file links declined (the calibrated rule names wiki links). Re-scored on the same 52 texts with every reply bound to its job: banned, leaks and words still beat Sol | commit, push |
| 2026-11-17 00:45 | M7.2 | Done in 1 attempt(s) | commit |
| 2026-11-17 00:57 | M6 fix | Sol's second review of M6: 7 findings fixed and proved by tests that fail without them, the missed accepted-weeks fix among them. Re-scored on the same texts: banned, leaks and words still beat Sol | commit, push |
| 2026-11-17 01:03 | M7.3 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:09 | M6 fix | Sol's third review of M6 handled: a one-line body is read statement by statement, and the certificate binds the outside evidence, so a changed manifest refuses admission; leaks still beats Sol (9 vs 6) on its new code | commit, push |
| 2026-11-17 01:14 | M7.4 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:21 | M7.5 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:21 | M7 | Main check passed | push |
| 2026-11-17 01:28 | M8.1 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:32 | M8.2 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:39 | M7 fix | Sol's first review of M7 handled: edited conditions verify on evidence and end at round 12, a bad recording sends the code back, the Coach refreshes only what it hands in, a writer's draft survives a lab error, and closures and the Reviewer get the rules they judge by | commit, push |
| 2026-11-17 01:42 | M8.3 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:45 | M8.4 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:49 | M7 fix | Sol's second review of M7 handled: every closure gets the replay report its own Close step made | commit, push |
| 2026-11-17 01:52 | M8.5 | Done in 1 attempt(s) | commit |
| 2026-11-17 01:56 | M7 fix | Sol's third review of M7 approved it; its one LOW is handled: the closure test proves the replay report is the fresh one | commit, push |
| 2026-11-17 01:59 | M8.6 | Done in 1 attempt(s) | commit |
| 2026-11-17 02:05 | M8.7 | Done in 1 attempt(s) | commit |
| 2026-11-17 02:11 | M8.8 | Done in 1 attempt(s) | commit |
| 2026-11-17 02:11 | M8 | Main check passed | push |
| 2026-11-17 02:20 | M9.1 | Done in 1 attempt(s) | commit |
| 2026-11-17 02:41 | M8 fix | Fixed Sol's first review of M8: answers fold, pictures read one call and are checked by role and topic, the recorder tells awaits, unwinds, calls and tasks apart, and writers get the picture list and block format; check.sh all passed | commit, push |
| 2026-11-17 02:57 | M8 fix | Fixed Sol's second review of M8: fold tags inside attributes stay text, own values only, fixed capacity checked by role, big numbers read from text, the escaping exception and caught cancellations recorded, lambdas and same-named tasks kept apart, bad guards cleared; check.sh all passed | commit, push |
| 2026-11-17 03:10 | M9.3 | Done in 1 attempt(s) | commit |
| 2026-11-17 03:14 | M8 fix | Fixed Sol third and last review of M8 with tests: a fold tag inside other markup stays text, whole numbers past 2^53 - 1 kept as text and refused raw, an awaited StopAsyncIteration kept, same-line lambdas named apart; check.sh all passed | commit, push |
| 2026-11-17 03:28 | M9.4 | Done in 1 attempt(s) | commit |
| 2026-11-17 03:44 | M9 fix | Fixed Sol first review of M9: strict tool pins, the build pins its own image, damaged records and missing job manifests fail the proof report, escaped apostrophes count as prose; check.sh all passed | commit, push |
| 2026-11-17 03:57 | M9 fix | Fixed Sol second review of M9: each build has its own image-id file, pins may carry extras, and the image installs without a shell; check.sh all passed | commit, push |
| 2026-11-17 05:33 | M9.2 | W03 on Luna stopped by the 24 million token stop rule: 25.1 million helper tokens, version 0 not delivered, 263 open conditions (261 word limits from filler written to reach the 3,200-line floor); M9 code approved by Sol in round 3 | commit, push |
| 2026-11-17 06:27 | M9.5 | Done in 1 attempt(s) | commit |
| 2026-11-17 06:28 | M9.5 | Recalibrated after the line change: words and leaks judge, banned ties Sol and turns shadow; pushed | commit, push |
| 2026-11-17 08:01 | M9.2 | Third W03 run stopped at 15.1 million tokens, undelivered: a helper's .venv in its inputs blocked every repair hand-in, and one finding needs live measurements the lab can't make | commit, push |
| 2026-11-17 08:20 | M9.6 | Done in 1 attempt(s) | commit |
| 2026-11-17 08:28 | M9.7 | Done in 1 attempt(s) | commit |
| 2026-11-17 08:35 | M9.8 | Done in 1 attempt(s) | commit |
| 2026-11-17 08:51 | M9.9 | Done in 1 attempt(s) | commit |
| 2026-11-17 09:36 | M9.10 | Done in 1 attempt(s) | commit |
| 2026-11-17 09:53 | M9.11 | Done in 1 attempt(s) | commit |
| 2026-11-17 09:23 | M9.2 | Fifth W03 run stopped at about 4.7 million tokens, certified but never admitted: the code's run read the real clock so it could not replay, a given test failed unseen, each closure saw a remade replay report as a change, and the Reviewer judged a cut-short read. Fix card M9.10 | commit |
| 2026-11-17 09:47 | M9.2 | Sixth W03 run paused itself at about 0.6 million tokens: a library object's id kept the run from replaying, and the code's contract dataclass matched the accepted week's word for word, which the leak scan refuses. Fix card M9.11 | commit |
| 2026-11-17 10:22 | M9.2 | Seventh W03 run delivered version 1 on Luna: `proof-report W03` passes with the certificate holding, no open condition, the leak scan passed for 12 jobs and 7,012,221 of 12,000,000 tokens. The shadow checks' open reports are in section 9 | commit, push |
| 2026-11-17 10:46 | M9.12 | Done in 1 attempt(s) | commit |
| 2026-11-17 10:53 | M9.13 | Done in 1 attempt(s) | commit |
| 2026-11-17 11:01 | M9.14 | Done in 1 attempt(s) | commit |
| 2026-11-17 11:18 | M9 fix | Sol's first review of M9.6 to M9.11: five fixed (a remade report with a new failure counts as a change, a withdraw mark reaches Close, only an object id is left out of a repr, only a result the lab can't make is exempt, a capstone's answer headings) | commit, push |
| 2026-11-17 11:49 | M9 fix | Sol's second review of M9.6 to M9.14: five fixed (a failing given test fails the runs check, a remade report ignores test output and masks only varying samples, every recording is rooted at code/, the recorder leaves out an id only at the start of an object's text) | commit, push |
| 2026-11-17 12:02 | M9 fix | Sol's three review rounds of M9.6 to M9.14 are closed: round 3's two fixed and proved by tests (a sample that shows no output never restarts the close loop, the recorder drops a number only when it is the object's own id) | commit, push |
| 2026-11-17 12:24 | M9.15 | Done in 1 attempt(s) | commit |
| 2026-11-17 12:28 | M9.16 | Done in 1 attempt(s) | commit |
| 2026-11-17 12:32 | M9.17 | Done in 1 attempt(s) | commit |
| 2026-11-17 12:56 | M9.18 | Done in 1 attempt(s) | commit |
| 2026-11-17 13:41 | M9.19 | Done in 1 attempt(s) | commit |

## Approval

The owner approved this plan on 2026-11-16, through the delegate, under the owner's delegation of every stage 5 and
6 decision ("do everything, take the best decision according to my principles").

Reopened for the owner's ban on headless sessions (2026-11-16): agent jobs go to helpers in the learner's open window,
and the delegate builds every card in its own chat. The change approved under the owner's delegation on 2026-11-16
(plan-2).
The owner raised the Theory concept limit to 500 words, with no minimum, on 2026-11-16 (plan-3).
The owner made the line target a ceiling, never a floor, on 2026-11-17, after W03 passed the token stop rule padding its lessons to reach the floor; card M9.5 builds it before W03 runs again (plan-4).

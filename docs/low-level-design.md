# Low-level design for curriculum_forge, round 1

Owner: Hari
Date: 2026-11-16
High-level design: [design.md](design.md) (design-3)
Status: Approved

This doc designs the inside of `forge` before any code exists. Round 1 builds only what the five AI Engineering
proof weeks need. Every fact decided earlier stays in its own doc; this doc points to it.

## 1. What this design builds on

| What | Where it comes from | Used in step |
| --- | --- | --- |
| Must-haves (18 of 30 sessions) | Pitch, Must-haves | 2, 6, 12 |
| Parts, tools and languages (Rust engine, TypeScript page, Python recorder) | Design, Chosen structure and Tools | 2, 8 |
| Folder map (repository and course folder) | Design, Folder map | 2, 9, 10 |
| Design drivers: clean delivery, usage, truth of code and visualizations, pause and resume | Design, Design drivers | 3, 5, 9 |
| The loop (the repo engine's method), "clean means the final version", who may write where | Design, Chosen structure | 4, 5, 6 |
| Failure rules and their values (time limits, retries, waits) | Design, Failures | 5, 7 |
| Security rules (staging folders, read-only Reviewer, lab containers, the reading page's policy) | Design, Security | 6, 7, 9 |
| Privacy table | Design, Privacy | 7 |
| Word list | Brief, Word list | 8 |
| Needs N1 to N17 with their pass tests | Brief, Needs | 6, 9 |
| Decision notes | Design, Decisions | 11 |
| Tests T1 to T3 after stage 5 | agreed.txt, Part E | 9 |
| CI on a private GitHub repo (owner, 2026-11-16) | This stage | 10 |

## 2. Modules

Each module hides one decision that is likely to change.

| Decision | Why it might change | Module that hides it |
| --- | --- | --- |
| How a file is written safely, locked and hashed | Windows and Mac handle renames and locks differently | files |
| How a course's data is laid out and checked | Each new course and the Designer (round 2) will add fields | course |
| When a package is clean, how conditions close, what a code change remakes | The owner's findings add rules | package |
| The recorded run format | New lesson languages and new visualization types need new fields | recording |
| How each exact rule is measured | Rules get added and calibrated against Sol (goals 31, 32) | checks |
| How the reading page looks and stays safe | Fable's website replaces it later | page |
| What each agent is told and how a job is handed to the learner's window and taken back | Briefs get tuned after T1 and T2; the job hand-off may change with MCP and the tools | agents |
| How lesson code runs in a lab | Docker and Podman differ; new labs (GPU, databases) arrive | runs |
| The order of work for one package, retries and waits | Retry values and pause rules get tuned | engine |
| How learners and AI tools reach the engine | MCP changes; more front doors (a website) come later | forge |

```mermaid
flowchart LR
    subgraph edgeIn[Edge that starts work]
        forge[forge: api, mcp, cli, settings]
    end
    subgraph app[Application]
        engine[engine]
    end
    subgraph core[Core: pure rules]
        package[package]
        checks[checks]
        page[page]
        recording[recording]
        course[course]
    end
    subgraph edgeOut[Edge that talks to the outside]
        agents[agents: job desk]
        runs[runs: Docker, Podman]
    end
    forge --> engine
    engine --> package
    engine --> checks
    engine --> page
    engine --> agents
    engine --> runs
    checks --> package
    page --> package
    agents --> package
    runs --> recording
```

The map shows the main links. Step 3 lists every link, including the links to course, recording and files.

| Module | Job | Hides | Owns this data |
| --- | --- | --- | --- |
| files | Writes files atomically, takes the course lock, hashes files | Temporary names, renames, flushes, lock files, SHA-256 | Nothing |
| course | Loads and checks a course once: profile, week plans, templates, tone rules, visualization map, lab setup, prior work | The course data's file formats | course.json, design/ |
| package | Knows a package's lifecycle, its brief, documents, conditions and their closures, dependency map, usage ledger and versions; decides the next action | The rules for clean, conditions, closure and invalidation | state.json, log.jsonl, drafts/, code/, checks/, review/, usage.json, delivered/ |
| recording | Defines the recorded run, reads it, finds values in it | The recorded run's fields | Nothing (the format only) |
| checks | Runs every exact check as a pure function, each with its mode (judging or shadow) | How each rule is measured | Nothing (reports go to package) |
| page | Renders the reading page and checks the assembled page | HTML layout, escaping, the content security policy | Nothing (the page goes to package) |
| agents | Runs one agent job: staging folder, brief, input manifest, leak scan, the job desk hand-off, reply shape, usage | Brief contents and the job files' layout | sessions/ |
| runs | Runs lesson code and tests in lab containers, records runs, replays outputs, runs the learner's own code | Container calls, limits, the recorder's use | runs/, replay/, learner-runs/ |
| engine | Runs one package's loop: asks package for the next action, does it, hands the result back; retries and waits | The order of calls, retry and wait values, pause handling | Nothing |
| forge | The program: internal API, MCP server, command line, background job, settings | MCP and command-line details, starting the job, reading settings | Nothing |

Two support crates sit outside the product: `testkit` (fakes and fixture courses, used only by tests) and
`forge-tools` (hand-run tools: imports and calibration).

**The split that lost.** A first split followed the loop's steps: build, write, check, coach, review, deliver.
Each step needed the same rules for hashes, findings and invalidation, so the rules would live in six places.
The split by knowledge keeps every rule about a package in one module, `package`.

**Mapping to the high-level folder map.** The design named nine folders under src/. This design keeps the same
areas and refines them; the folder map in design.md changes with the owner's yes.

| High-level folder | Becomes |
| --- | --- |
| src/api, src/mcp, src/cli | crates/forge (modules api, mcp, cli, settings) |
| src/loop | crates/engine (the loop) and crates/package (its rules) |
| src/agents | crates/agents |
| src/runner | crates/runs and crates/recording |
| src/checks | crates/checks |
| src/warehouse | crates/files, with each warehouse owned by the module that owns its data (course, package, agents, runs) |
| src/page | crates/page |

## 3. Dependency rules

Each module is its own crate in one Cargo workspace. Cargo refuses loops between crates, and a crate's private
items can't be reached from outside, so the compiler enforces most rules. One test enforces the rest.

```mermaid
flowchart LR
    subgraph edgeIn[Edge that starts work]
        forge[forge]
    end
    subgraph app[Application, defines Clock]
        engine[engine]
    end
    subgraph core[Core]
        package[package]
        checks[checks]
        page[page]
    end
    subgraph edgeOut[Edge that fills ports]
        agents[agents, defines JobDesk; the file desk adapter]
        runs[runs, defines Lab; the container adapter]
    end
    forge --> engine
    engine --> package
    engine --> checks
    engine --> page
    engine --> agents
    engine --> runs
    testkit[testkit: FakeDesk, FakeLab, FakeClock] -.->|fills in tests| agents
    testkit -.->|fills in tests| runs
    testkit -.->|fills in tests| engine
```

| Module | Core or edge | May use | Must not use |
| --- | --- | --- | --- |
| files | Foundation library | Nothing inside the project | Every other module |
| course | Core types, loaded at the edge | files | Every other module |
| recording | Core | Nothing inside the project | Every other module |
| package | Core | course, files | checks, page, agents, runs, engine, forge |
| checks | Core, pure | package, course, recording | files, page, agents, runs, engine, forge |
| page | Core, pure | package, course, recording | files, checks, agents, runs, engine, forge |
| agents | Edge | package, course, files | checks, page, runs, engine, forge |
| runs | Edge | recording, course, package, files | checks, page, agents, engine, forge |
| engine | Application | package, course, recording, checks, page, agents, runs, files | forge |
| forge | Edge that starts work | engine, package, course, agents, runs, files | checks, page, recording |
| testkit | Tests only | Every product module | Never a normal dependency of a product module |
| forge-tools | Hand-run tools | course, checks, agents, recording, files | engine, forge |

`package` and `course` use `files` only inside a private storage file; their rules are pure functions that take
values and return values. `checks` and `page` touch no files at all.

| Port | Defined by | Adapters |
| --- | --- | --- |
| JobDesk: post one job for a helper in the learner's open window and take back its reply | agents | FileDesk (job files in the package folder, shared with the MCP server), FakeDesk (testkit) |
| Lab: run one command in a lab container, start and stop lab services | runs | ContainerLab (Docker or Podman, the same calls), FakeLab (testkit) |
| Clock: tell the time and wait | engine | SystemClock, FakeClock (testkit) |

No port for files: tests use a real temporary folder, which is fast and catches real rename and lock problems.

The rule for the boundary checker, a test in tests/repo_rules.rs that reads `cargo metadata`:

```rust
// tests/repo_rules.rs
const ALLOWED: &[(&str, &[&str])] = &[
    ("files", &[]),
    ("course", &["files"]),
    ("recording", &[]),
    ("package", &["course", "files"]),
    ("checks", &["package", "course", "recording"]),
    ("page", &["package", "course", "recording"]),
    ("agents", &["package", "course", "files"]),
    ("runs", &["recording", "course", "package", "files"]),
    ("engine", &["package", "course", "recording", "checks", "page", "agents", "runs", "files"]),
    ("forge", &["engine", "package", "course", "agents", "runs", "files"]),
    ("forge-tools", &["course", "checks", "agents", "recording", "files"]),
];

#[test]
fn every_crate_uses_only_its_allowed_crates() { /* compare cargo metadata's normal deps with ALLOWED */ }

#[test]
fn testkit_is_only_a_dev_dependency() { /* no product crate lists testkit under [dependencies] */ }
```

Private code: every item is private unless marked `pub`; helpers shared inside a crate use `pub(crate)`. Each
crate's public face is its `lib.rs`.

## 4. Logic style for each module

| Module | Style | Reason |
| --- | --- | --- |
| files | Simple steps | Write, rename, lock, hash |
| course | Simple steps that build checked types | Load once, check once, then trust the types |
| package | Domain model with a state chart, plus pure functions for the next action, closure, invalidation and usage | A package moves through phases, and its rules depend on each other |
| recording | Pure functions | Parse a recorded run and look up values |
| checks | Pure functions, one per rule | Each check takes the package snapshot and returns findings |
| page | Pure functions | Documents and recorded runs in, page bytes out |
| agents | Simple steps | Stage, brief, scan, post the job, wait, check the reply, return |
| runs | Simple steps | Start the lab, run, record, return |
| engine | Simple steps (the imperative shell) | Ask package, do the action, hand back the outcome |
| forge | Simple steps | Each command or MCP tool calls one API function |

## 5. Data

### Core types

| Type | Fields | Rules that always hold | Owner module |
| --- | --- | --- | --- |
| PackageId | Text such as "W03" | Exists in the course's curriculum; checked once when made | course |
| Course | Folder, profile, curriculum, week plans, templates, tone rules, visualization map, lab setup, prior work | Every plan, template and map entry parsed and checked at load; a bad file stops the load | course |
| WeekPlan | Days, line bands, tools, objective, concepts, builds, notes, bugs, defense questions, measured items, checkpoint, interview, contracts in and out | The repo's compiled plan fields, read as they are | course |
| LabSetup | Images, services, devices, time and memory limits, network | Every image is pinned by digest; no service has internet | course |
| PriorWork | Earlier weeks' accepted packages, reference code, contracts, taught-topic index | Only weeks before the target; never the target week | course |
| FileHash | SHA-256 of a file's bytes | 64 lowercase hex characters | files |
| Document | Kind (Theory, Practical, Answers), text, hash, sections with line ranges | Text is UTF-8 Markdown; sections come from its headings | package |
| Place | Document kind, section, line range | Points inside the document's current text | package |
| Finding | FindingId (from its source, document, section and rule, never line numbers), source (a check's name or the Reviewer), place, what is wrong, the fix, the hashes it was judged on | Frozen at merge into a Condition | package |
| Condition | Number (C1, C2 and so on), the finding, status, tries, a log of each status change with its evidence | Status changes only as the condition chart allows; only the engine records Closed | package |
| CheckReport | Check name, the check's implementation hash, the rule data's hash, mode, judged hashes, findings | A report counts only while all three hashes match: the files, the check's code and the rule data it used | package (stored), checks (made) |
| CheckRecord | Check name, mode (judging or shadow), implementation hash, hand-marked texts used, right answers for the check and for Sol, total time for the check and for Sol, Sol's model and effort, date, the private evidence file's hash | Judging only when texts are at least 10, the check is right more often than Sol and faster, and the implementation hash matches the current code (goals 31, 32) | checks (crates/checks/modes.json, written only by forge-tools calibrate) |
| Review | Document kind, the full review's session and the hashes it judged, then each closure: its base hashes, the diff it judged, its verdicts | One full review per document per version; each closure's base is the last closure's result | package |
| UsageEntry | SessionId, whose tokens (the helper's, or the parent window's turns that took or handed in that job), role, tool, model, input, cached input and output tokens, taken and handed-in times; pending until the helper's log shows it ended, or unknown when no log matches | Written once its helper has ended, never changed after; a stale helper still running stays pending; the parent window's tokens are counted apart from the helper's, so nothing counts twice | package |
| Version | Number from 1, delivered time, every file's hash | Never changes once written | package |
| SessionId | Package, version, step number, role, job, attempt, such as W03-v1-0007-reviewer-theory-a1; also the job's id. The step number leaves out the commits that only recorded usage, which state.json counts apart, so recording usage never moves a job's id | Unique in the course: step numbers never restart within a version, and a reissue gets the next attempt number | agents |
| InputManifest | Every file an agent may read, with its hash and source | Written before the job is posted; the leak scan passed on exactly these files | agents |
| RecordingId | Hash of every declared input of the run: the whole code folder's tree hash, the entry point and its arguments, the environment set for the run, the lab image digest, each lab service's image digest and seed data hash, and the recorder's version | The same inputs always give the same id; lab services start fresh from their seed data for every recorded run, so no state carries over | recording |
| RecordedRun | RecordingId, code file and hash, entry, image digest, steps (call, line, return, exception, with values), output, exit code, truncated flag | Steps in time order; capped at the lab setup's size limit, with the truncated flag set | recording |
| VisualizationEntry | Id, topic or Practical part, one of the 15 types, role (main, helper, flow map), the recording and the values it shows, or a cited source for a still | Every shown value can be found in its recording | package |

### The package's phase

One field, `phase`, replaces flags that could disagree.

The phases follow design.md, "Built on three sources": preparation runs ahead, and the promise starts at commit.

```mermaid
stateDiagram-v2
    state "Preparing" as Preparing
    state "Paused" as Paused
    state "Ready (certified)" as Ready
    state "Committed" as Committed
    state "Delivered (version N)" as Delivered
    [*] --> Preparing : course setup, or the previous package is delivered
    Preparing --> Preparing : a step's outcome is committed, or an agent job waits for a window
    Preparing --> Paused : lab or disk problem, missing private folder, an engine fault, or the learner pauses
    Paused --> Preparing : the wake time passes, a newer forge starts, or the learner resumes
    Preparing --> Ready : every condition closed, every check passed, the page verified, the certificate written
    Ready --> Preparing : admission refused (certificate, previous package, rules, lab or disk)
    Ready --> Committed : the learner has asked, and admission passes
    Committed --> Delivered : the newest certified version is published, after tailoring ends
    Delivered --> Preparing : the owner asks for a remake (version N+1)
    Delivered --> [*]
```

**After commit, a package has one end: Delivered, clean (owner, 2026-11-16).** There is no held, stopped or failed
state. Committed waits on no model, plan, lab or Reviewer: tailoring is cut short instead, and the certified version
is always there to publish. Before commit nothing is promised, so Preparing and Paused are not ends. A package is
never given to the learner with an issue, and never handed back to anyone to fix.

`requested` is a separate flag: start_package sets it in any phase, and Ready moves to Committed only when it is
set. The commit record holds the deadline, written once: commit time plus FORGE_TAILOR_MINUTES. No pause, wait or
restart moves it.

A pause stores its kind. An automatic pause (lab, disk, missing private folder) stores its reason and wake time,
and resumes by itself. An agent job waiting for a window is not a pause: the package stays Preparing, and status
says "waiting for your AI tool" (plan limit, outage, signed out or no window open all look the same to the engine).
A learner's pause stays until resume_package. An engine (a bug in forge, unreadable package data, a check that crashes twice, accepted text found in an input) pauses only
that step: it is retried after 10 minutes, then hourly, and at once when a newer forge starts. It
is logged for us, because a fault is ours to fix, never the learner's. Pauses happen only in preparation.

### Preparation: the repo engine's loop

The method and its reasons live in design.md, "The repo engine's method, made lightweight". This is how the code
follows it. Each step is one action of `next_action`; small fresh helpers in the learner's window replace the repo
engine's one huge session. A "session" below is one agent job, run by one fresh helper. "Resumes the same session"
means the job ticket asks the skill to continue the same helper where the tool allows; otherwise a fresh helper gets
the staged files and the frozen failures or findings.

| Step | What runs | Writes |
| --- | --- | --- |
| 1 Plan | Engine: freezes the brief (week plan, sources, the previous week's acceptance, instructions), hashed | brief.json |
| 2 Write | Package Maker: the code and tests first; the engine runs and records them; then one session per document. After each session hands in, the engine runs the exact checks (and records and replays the code) on its staged files and resumes the same session with every failure, at most twice; agents never run lesson code themselves. Anything still failing becomes a condition at Examine | code/, runs/, drafts/ |
| 3 Coach | Coach tailors to the learner's profile | drafts/ |
| 4 Examine | Engine: every exact check. Reviewer: one fresh read-only session on the committed package, the eight review areas plus tone (see "The checks"), with evidence. Both at the same time | checks/, review/ |
| 5 Merge | Engine: every finding and failed check frozen as a numbered condition | conditions.json |
| 6 Repair | Package Maker, fresh session, whole package in view: fixes every open condition and marks each edited, then self-verified with evidence | drafts/, code/, conditions.json |
| 7 Close | Engine reruns every check (and records changed code). The same Reviewer session, resumed, judges only the self-verified conditions against the repair's diff | conditions.json, review/ |
| 8 Accept | Engine, once every condition is closed and every check passed on this exact version: the acceptance record with every file's hash | acceptance.json |
| 9 Certify | Engine builds and verifies the reading page, then writes the certificate: every file's hash, the check reports, the review verdicts, and the hashes of the brief, the checks' code and rule data, the previous package's delivered version and the learner profile used. Phase becomes Ready | page/, certificate.json |

Steps 6 and 7 repeat until every condition is closed; each closure's base moves to the last repair, so each round
judges only the newest diff.

**Orders.** One pass of steps 1 to 9 is an order, with at most 12 rounds of steps 6 and 7, and at most 3 sessions
for each writing action (the code, each document, the Coach). A writing action that uses its 3 sessions without a
result, such as code whose tests still fail, ends the order like a stuck condition. A condition still open
after its third try, or any condition open after round 12, ends the order: the next order rewrites the parts those
conditions name from scratch, with a fresh brief that carries the conditions. A package gets at most 3 orders; a
third order that ends open is an engine fault (a preparation pause, logged for us). The measure (orders left, rounds
left, tries left, sessions left) falls on every step and can't go below zero, so preparation ends as long as
windows keep taking its jobs and answering them in time. Waiting for a window is not a step and spends nothing.

### After commit: admission, tailoring, delivery

| Step | What runs | Writes |
| --- | --- | --- |
| A1 Admit | Engine, code only, in seconds: the certificate's hashes match the files; the previous package's delivered version, the checks' code and the rule data are unchanged; the lab images are present; the recorded runs replay on this computer; the disk has room for the certified version plus the delivery reserve. Refused: phase goes back to Preparing, and `next_action` redoes only what the stale hashes name | admission.json |
| A2 Commit | Engine: records the commit and its deadline, once. It pre-writes everything publication needs: the certified version as delivered/vN.pending, and its publication files (the redo journal, the next state.json and the next current mark) as pending files, plus a spare reserve file | commit.json, delivered/vN.pending, publication files, reserve |
| A3 Tailor, at most 3 attempts | Coach (fresh session) proposes changes from the learner's latest results, each to one part. The engine assembles a candidate and runs every exact check on the whole package; a fresh Reviewer that wrote none of it judges each change. Passing changes form a new certified version, pre-written with its own pending folder and publication files only if the disk has room above the reserve; a failing change is dropped. Each job's time limit is the smaller of FORGE_JOB_MINUTES and the time left to the deadline; at the deadline the open job is closed as stale (a late reply is refused) and Deliver runs without waiting for it. Tailoring's files are capped by FORGE_TAILOR_DISK_MB | tailoring/aN/ |
| A4 Deliver | Engine: checks the newest certified version's hashes again, then renames its pending folder to vN and its pending publication files into place; renames need no new space. Only after the new state.json is durable are the reserve and older pending files deleted. A crash in between replays the pre-written journal on restart | delivered/vN/ and the current mark |

Tailoring ends at its third attempt, at the deadline, or when the Coach proposes no change; a job nobody takes
simply runs into the deadline. A4 needs no model. In round 1 there are no learner results, so A3 proposes nothing and the certified
version is delivered as it is.

### The checks

forge keeps the repo engine's checks and adds its own. No two checks judge the same thing, and none can clash
(owner, 2026-11-16). forge's line, word, sentence and concept limits stay as they are. Every code check still
passes the A/B rule before it judges (goals 31, 32); until then its item stays with the Reviewer.

| Check | Judges | From |
| --- | --- | --- |
| Lines | Each document's line ceiling: at most 500 lines a weekday study day, so a week holds at most 2,500; weekend days add none (goals 1 and 3; goals 2 and 4 are struck). Shorter is no finding (owner, 2026-11-17) | forge |
| Words | A sentence has at most 20 words; a Theory concept at most 500 (owner, 2026-11-16; no minimum) and a Practical paragraph at most 100; a Round 1 part's opening 50 to 70, as the approved template sets. Code, output, tables, diagrams, headings, bullet items and short instructions don't count (goals 13 to 16) | forge |
| Template shape | The approved template's parts and headings, in order (goals 21 to 24) | forge |
| Plan coverage | Every concept, bug, defense question, measured number and checkpoint item in the week plan has a home | forge (the repo's G6 plan part) |
| Output replay | Every runnable sample, shown output, given test and solution runs in the lab and matches. The Practical's given tests pass on its sealed reference build within the week's time limit. Code in a "Needs …" hardware callout never runs and shows no invented numbers. SQL runs on a fresh database | forge, with the repo's G5 rules |
| Visualization values | Every shown value matches its recorded run; the assembled page matches the visualization manifest | forge |
| No accepted text | No agent input holds the target week's accepted text | forge |
| Taught before used | Every term is taught in this package or an earlier one, by the topic index | repo G7 |
| Answers | Every exercise, step and Your turn has an answer; every bug has its Break it debrief in the answer file. Whether the answer starts folded belongs to No answer leaks | repo G8 |
| No answer leaks | Every answer callout starts folded; no answer code appears in a learner package; a Practical's bug drills show no bug's cause, fix or guard (the template's worked story before Bug 1 is exempt, as in the repo), no filled Cause, Fix or Guard column, and no hint code beyond signatures; a bug names its concept only inside its folded hint; a capstone shows no sealed code | repo G9 |
| Banned content | No time estimates, meta lines, internal codes, dialogue characters or em dashes; none of the tone lint's banned words; no title-case headings | repo G3, without its word counts |
| Links | Every link and file reference resolves. A web link's result is recorded once per version and never fetched again for the same bytes, so it can't flip | repo G4 |
| Build flow | Round 1 has one part per topic of the plan. Each part has no heading inside it, setup commands before Step 1, and 2 to 4 labelled steps in order, each with Write, Done when and its folded answer in that order; at most 3 tests, each inside a folded answer; and it ends with Reuse it, holding a template block, then Your turn. No Round 1 table row holds a placeholder for a real value. Your turn's answer belongs to Answers, and the 50-to-70-word part opening (the approved template's rule, goal 23) to Words | repo G11 on the approved template, without its answer and word predicates |
| Capstone companion | A capstone's companion kit builds and passes its own checks | repo G10 |
| Reviewer | One fresh session judges eight areas with evidence: correctness, teaching depth, examples, exercise readiness, curriculum fidelity, continuity (blocking), coherence, and assessment and claim integrity; plus tone | the repo's rubric |

Left out as overlaps: the repo's line bands (G2) and sentence and concept word counts (Words covers them), its
layout check (G1; Template shape and the visualization manifest cover it), and G6's continuity scan (the
Reviewer's blocking continuity area covers it).

### A condition's status

```mermaid
stateDiagram-v2
    state "Self-verified" as SelfVerified
    state "Withdrawal proposed" as Proposed
    [*] --> Open : merge freezes a finding or a failed check
    Open --> Edited : the repair session changes the text or code
    Edited --> SelfVerified : the repair session gives its evidence
    SelfVerified --> Closed : the check passes, or the Reviewer says FIXED with the line
    SelfVerified --> Open : the Reviewer says STILL OPEN (tries + 1)
    Open --> Rewrite : still open after its third try, or after the order's round 12
    Edited --> Rewrite : still edited after the order's round 12
    Open --> Proposed : the Reviewer retracts its own condition, with a reason
    Proposed --> Withdrawn : a second fresh Reviewer session agrees
    Proposed --> Open : the second session disagrees
    Closed --> [*]
    Withdrawn --> [*]
    Rewrite --> [*]
```

- The repair session can't close its own conditions; only the check or the Reviewer can.
- A regression or a change no condition asked for, inside the repair's diff, with evidence and the rule it
  breaks, becomes a new condition. Nothing outside the diff and no style preference is ever raised at closure.
- A closed condition is never rechecked.
- Rewrite replaces the repo engine's REPORT_OWNER (reached once in 30 weeks, for a duplicate condition): the order
  ends, and the next order rewrites that part from scratch. The owner is never asked.

**The dependency map** serves the code and its recordings:

| When this changes | These are made again, by code |
| --- | --- |
| A code file | Its recorded runs, then every shown output and visualization fed by them, then every exact check |
| Any document | Its replay report (replay/report.json: the given tests, every sample's output and every web link's answer), remade at the next check step, then every exact check over the whole package |

### The next action

`package` decides the next action from its evidence with one pure function; the first rule that matches wins, so
a resumed package lands on exactly the interrupted step.

| Order | When | Next action |
| --- | --- | --- |
| 0 | Delivered, and no remake asked | Nothing |
| 0a | Committed | Tailor while an attempt, time before the deadline and plan remain, and the last attempt didn't report "no change"; otherwise Deliver |
| 0b | Ready and requested | Admit; if it passes, Commit |
| 0c | Ready and not requested | Nothing: wait for start_package |
| 0d | The order ended with a condition in Rewrite, and fewer than 3 orders used | Start the next order: Plan again, with a fresh brief for the named parts |
| 1 | No frozen brief | Plan (engine) |
| 2 | No code, or its tests fail before any document exists | Write code (Package Maker), while this order has code sessions left; otherwise the order ends |
| 3 | The code's inputs have no recorded run | Record and test (engine) |
| 4 | A document is missing, in the order Theory, Practical, Answers | Write that document (Package Maker) |
| 5 | The Coach hasn't tailored this version | Coach |
| 6 | No examination of the committed package | Examine: every check and the Reviewer (fresh session) |
| 7 | Examined, conditions not yet frozen | Merge (engine) |
| 8 | Any condition is open | Repair (Package Maker) |
| 9 | Any condition is self-verified | Close: rerun every check; resume the Reviewer on the diff |
| 10 | A withdrawal is proposed | Second review (a fresh Reviewer session) |
| 11 | Every condition is closed or withdrawn, and every check passed on this exact version | Accept, build and verify the page, then Certify |

```mermaid
flowchart TD
    P[Plan] --> C[Write code] --> R[Record and test] --> W[Write documents] --> Co[Coach] --> E[Examine: checks and one Reviewer]
    E --> M[Merge into numbered conditions]
    M -->|none| A[Accept and certify: Ready]
    M --> Re[Repair]
    Re --> Cl[Close: checks rerun; same Reviewer judges only the diff]
    Cl -->|any open, tries and rounds left| Re
    Cl -->|a part out of tries| O[Next order rewrites that part]
    O --> P
    Cl -->|all closed| A
    A -->|the learner asks| Ad[Admit, in code]
    Ad -->|refused| P
    Ad -->|passes| Cm[Commit: deadline written once]
    Cm --> T[Tailor: at most 3 attempts]
    T --> D[Deliver the newest certified version]
```

Usage never stops a package. A week past half a window is flagged in its log and its status, and T2 measures it.

### Main reads and writes

| Read or write | How often | Key |
| --- | --- | --- |
| Load the course | Once per job start | The course folder |
| Read and write a package's state | Before and after every step | packages/ID/state.json, with the step number |
| Commit a step's outcome | About 15 to 40 times a week | The step number; a commit mark in state.json |
| Write a session's records | Once per session attempt | sessions/SessionId/ |
| Find a recorded run | Every check and every render | runs/RecordingId.json |
| Find the replay report | Output replay and Links | replay/report.json, kept by Examine and each Close with the checks it fed; a link answer in it is never fetched again |
| Read check reports | Every Check step | checks/CHECK.json, with judged hashes inside |
| Read findings and reviews | Every next-action decision | review/findings.json by FindingId; review/reviews.json by document |
| Append usage | Read at the start of every turn of the package's loop, so also before a pause, a wait or a delivery returns and on every restart; written once per job attempt when its helper's log shows it ended, and once per parent window turn that took or handed in a job, until no turn that named the job is still open | usage.json, by SessionId |
| Write the certificate | Once per order that ends clean | certificate.json, with every hash it binds |
| Admit and commit | Once per request; admission again after each refusal | admission.json; commit.json, written once with its deadline |
| Write a tailoring attempt | At most 3 times per committed package | tailoring/aN/ |
| Write a delivered version | Once per version | delivered/vN/ and the current mark |
| Status for the AI tool | Whenever the learner asks | state.json, read without the lock |

```mermaid
erDiagram
    PACKAGE ||--o{ SESSION : runs
    PACKAGE ||--o{ DOCUMENT : has
    PACKAGE ||--o{ FINDING : has
    PACKAGE ||--o{ CHECK_REPORT : has
    PACKAGE ||--o{ USAGE_ENTRY : logs
    PACKAGE ||--o{ VERSION : delivers
    DOCUMENT ||--o{ VISUALIZATION : shows
    VISUALIZATION }o--|| RECORDED_RUN : "is fed by"
    PACKAGE {
        string id PK
        string phase
        int step
        int version
    }
    SESSION {
        string session_id PK
        string role
        string manifest_hash
    }
    DOCUMENT {
        string kind PK
        string hash
    }
    FINDING {
        string finding_id PK
        string source
        string status
        int fix_attempts
    }
    CHECK_REPORT {
        string check PK
        string judged_hashes
    }
    USAGE_ENTRY {
        string session_id FK
        int input_tokens
        int output_tokens
    }
    VERSION {
        int number PK
        string file_hashes
    }
    RECORDED_RUN {
        string recording_id PK
        string code_hash
    }
    VISUALIZATION {
        string id PK
        string type
        string recording_id FK
    }
```

### Writes that can run twice

| Write that can run twice | Why it can run twice | Key that makes it harmless |
| --- | --- | --- |
| Commit a step's outcome | The job dies mid-commit | The step number and its redo journal, as below |
| Post an agent job | The background job dies while a job is open | SessionId: on restart an open job with no accepted reply is closed as stale and posted again with the next attempt number; an accepted reply is taken from the output copied into its job folder at acceptance, checked against the hashes in its reply; the dead attempt's usage is read from the tool's logs |
| Take or hand in a job | The skill repeats next_job or submit_job | next_job from the same window returns the lease it already holds; submit_job with the same reply bytes returns the earlier result without counting again |
| Record a run | A Fix leaves the code unchanged | RecordingId over every declared input: an existing recording with that id is reused |
| Run the checks | A resumed job reaches Check again | Judged hashes, implementation hash and rule data hash: a report with all three the same is kept |
| Commit | The job dies after writing commit.json | commit.json is create-once: an existing one is kept, with its deadline unchanged; a half-written pending folder or reserve is written again from the certificate's hashes |
| A tailoring attempt | The job dies mid-attempt | The attempt number in tailoring/aN: a dead attempt counts as used, so the cap of 3 holds |
| Deliver a version | The job dies after writing vN but before the current mark | Version number and file hashes: an existing vN with the same hashes is kept; the current mark is rewritten |
| Import a course | The owner runs the import tool again | The source files' hashes: the whole design folder is replaced by one rename |
| Run my code | The learner runs the same code again | The same RecordingId rule over the learner's code folder and the part's inputs: the earlier run is returned |

**How a step commits.** state.json is the one commit point, and it holds an index of every committed file with
its hash. next_action and every reader see only what that index lists; a file on disk that the index doesn't
list, or whose hash differs, doesn't exist for them.

1. The step's new files are written to temporary names beside their final places, and flushed.
2. A redo journal, `commit-N.json`, lists each temporary name, its final name and its hash, and is flushed.
3. Each temporary file is renamed to its final name.
4. state.json is written to a temporary name with the new index and the commit mark for step N, then renamed.
5. The journal is deleted.

On start, a journal without its commit mark is replayed: each rename is redone if its temporary file still
exists, or skipped if the final file already has the listed hash; then steps 4 and 5 run. Temporary files with
no journal are deleted, and their step reruns. A crash at any point therefore leaves either the old step or the
whole new one.

### How stored files change

Every JSON file carries `"schema": 1`. The program reads the current schema and the one before it, upgrades on
read, and writes only the current one. A breaking change is a parallel change: add the new field, move every
reader, then drop the old field a release later. Round 1 has schema 1 only.

## 6. Public faces

Call sites, written first:

```rust
// crates/forge/src/cli/job.rs: the background job for one package
let settings = Settings::load()?;
let course = Course::open(&settings.course_dir)?;
let _lock = files::CourseLock::take(course.dir())?;
// The job desk and the lab are made on first use, so a committed package delivers even when neither is available.
let agents = OnFirstUse::new(|| Agents::new(FileDesk::new(course.dir()), settings.agent_settings(), LeakGuard::from_settings(&settings, &course)?));
let runs = OnFirstUse::new(|| Ok(Runs::new(runs::ContainerLab::detect(settings.container_tool)?)));
let outcome = engine::run_package(&Context { course: &course, agents: &agents, runs: &runs, clock: &SystemClock, settings: &settings }, package_id)?;
```

```rust
// crates/engine/src/lib.rs: the loop
let mut package = Package::open(ctx.course, id)?;
loop {
    let outcome = match package.next_action() {
        Action::Build => StepOutcome::Session(ctx.agents.run(AgentJob::Build, &package.snapshot(), None, &|d| ctx.clock.sleep(d))?),
        Action::Record => StepOutcome::Recorded(ctx.runs.record_package(ctx.course, &package.snapshot())?),
        Action::Check => StepOutcome::Checked(checks::run_all(&CheckInputs::new(ctx.course, &package.snapshot()))),
        Action::Certify => match page::build(ctx.course, &package.snapshot()) {
            Ok(verified) => StepOutcome::Certified(Certificate::new(&package.snapshot(), verified)),
            Err(page_findings) => StepOutcome::PageFailed(page_findings),
        },
        Action::Admit => StepOutcome::Admission(admission::check(ctx.course, ctx.runs, &package.certificate()?)),
        Action::Commit => StepOutcome::Committed(Commit::new(ctx.clock.now(), settings.tailor_minutes)),
        Action::Deliver => StepOutcome::Delivered(package.newest_certified()?),
        Action::Wait => return Ok(Outcome::Ready),
        Action::Done(version) => return Ok(Outcome::Delivered(version)),
        // Write, Coach, Review, Fix, Rewrite and Tailor run agent jobs the same way as Build
    };
    package.apply(outcome)?;
}
```

```rust
// crates/forge/src/mcp/tools.rs: one MCP tool
async fn start_package(&self, args: StartArgs) -> Result<CallToolResult, McpError> {
    let started = self.api.start_package(&args.course, PackageId::parse(&self.api.course(&args.course)?, &args.package)?, args.remake)?;
    Ok(CallToolResult::text(started.message()))
}
```

```rust
// crates/forge/src/mcp/tools.rs: the two job tools the forge skill loops on
async fn next_job(&self, args: NextJobArgs) -> Result<CallToolResult, McpError> {
    let ticket = self.api.next_job(&args.course, self.window_id)?; // a job, "wait", or "done"
    Ok(CallToolResult::structured(ticket))
}
async fn submit_job(&self, args: SubmitArgs) -> Result<CallToolResult, McpError> {
    let result = self.api.submit_job(&args.course, &args.job_id, &args.reply)?; // accepted, refused, or stale
    Ok(CallToolResult::structured(result))
}
```

The public faces derived from those calls:

| Module | Function | Takes | Gives back | Errors | Promise |
| --- | --- | --- | --- | --- | --- |
| files | write_atomic | Path, bytes | Nothing | Io, DiskFull | Readers see the old file or the new one, never half |
| files | CourseLock::take | Course folder | A lock, released when dropped | Locked (with the holder's process id) | One job per course |
| files | hash_file | Path | FileHash | Io | Same bytes, same hash |
| course | Course::open | Course folder | Course | CourseDataError (file and reason), Io | Every part is checked once; later code trusts it |
| course | PackageId::parse | Course, text | PackageId | UnknownPackage | Only ids in the curriculum |
| course | Course::prior_for | PackageId | PriorWork | None | Only weeks before the target |
| package | Package::open | Course, PackageId | Package | PackageDataError, Io | Creates the package folder on first use |
| package | next_action | Nothing | Action | None | Pure; the same evidence gives the same action |
| package | apply | StepOutcome | Nothing | OutcomeRejected (the outcome doesn't fit the action), Io, DiskFull | All of a step lands, or none of it, through the redo journal; applying the same step twice changes nothing; delivery accepts only a VerifiedPage |
| package | snapshot | Nothing | Snapshot: brief, documents, code, hashes, conditions, the diff since the last closure | None | Read-only |
| package | status | Nothing | Status: phase, step, order and round, usage share, versions | None | Reads only |
| package | certificate | Nothing | Certificate | NotReady | Counts only while every hash it binds matches |
| package | newest_certified | Nothing | The newest version whose certificate holds: the tailored one if any change passed, else the prepared one | None after commit: a committed package always has one | Delivery needs no model |
| package | admission::check | Course, runs, Certificate | Admitted, or Refused with the stale hashes | None | Code only, in seconds; never calls a model |
| package | remake | Nothing | Nothing | NotDelivered | Starts version N+1; keeps every delivered version |
| recording | RecordedRun::parse | Bytes | RecordedRun | BadRecording | Matches recording.schema.json |
| recording | RecordedRun::value_at | Step, name | A value | None (absent is a value) | Reads only |
| checks | run_all | CheckInputs (course, snapshot, recordings) | CheckReports | None; a panicking check becomes a failed report | Pure; judging checks block delivery, shadow checks only record |
| checks | list | Nothing | Each check's CheckRecord | None | Built from crates/checks/modes.json, embedded at build time; a check without a record is shadow |
| checks | shadow_rules | Nothing | The rules whose checks are in shadow mode | None | The Reviewer's brief lists exactly these, so every rule a check doesn't judge is judged by the Reviewer |
| page | build | Course, snapshot | VerifiedPage, or the page's findings | None | Renders, then verifies the assembled page: every visualization entry drawn, the policy present, no outside reference, no raw HTML. A VerifiedPage can only be made here |
| page | build_learner_run | Course, part, RecordedRun | VerifiedPage, or findings | None | Same rules as build |
| agents | Agents::run | AgentJob, snapshot, the deadline after commit, and a wait function the engine fills with its Clock (agents defines no clock) | SessionOutcome: staged files, reply, usage | WrongShape (refused twice, then twice again on the fresh job), DeadlinePassed, LeakFound, PrivateCorpusMissing | Posts the job and waits for its reply, however long no window takes it; each time a taken job goes unanswered for FORGE_JOB_MINUTES it is closed as stale and posted fresh, because waiting for a window is not a failure; never lists a file outside the manifest; never posts a job whose inputs failed the leak scan; in a proof course, never posts a job without the target week's accepted text to scan against |
| agents | read_usage | SessionId, the tool named when the job was taken | Usage for the helper and for the parent window's turns that called next_job or submit_job for that job, or pending, or unknown | None | Reads the tool's local session logs only, for every attempt: accepted, stale or interrupted; finds the helper's turns by the job id at the top of its brief, or, in a helper session whose task text the tool seals (Codex), by tool calls that name the job's folder, a turn that names no job counting for the job of the turn before; the parent's turns by the job id in their tool calls; a helper whose log hasn't ended stays pending |
| agents | desk::take, desk::submit | Course, the MCP server's window id and its tool (claude-code or codex); or a job id and a reply | A JobTicket, wait or done; or accepted, refused (the shape error) or stale | Io | The MCP side of FileDesk: a repeated take returns the same lease and records the tool for usage; submit, under the job's lock, keeps the same reply bytes' earlier result without counting again, judges a different reply after a refusal as the next try, refuses a reply whose read-only input copies changed, checks the reply against its role's schema and the staging folder, and on acceptance copies the staging output into the job folder with its hashes before answering; accepted and stale are final |
| agents | JobDesk::post, JobDesk::poll, JobDesk::close | JobTicket (job id, role, staging folder in the desk folder, brief path, reply schema path, continue_helper: the earlier job whose helper should go on, if any); a job id; a job id and why | Nothing; Waiting, Taken (since), Replied (reply), or RefusedTwice; Closed, or Replied when a reply was accepted first | Io | The engine's side of the port that FileDesk and FakeDesk fill; close rechecks the job under its lock, so a reply accepted first always wins; the staging folder is deleted only after the step that used it commits; never starts an AI session |
| runs | Runs::record_package | Course, snapshot | RecordReport: test results, RecordingIds, shown outputs | LabUnavailable, ContainerToolMissing | Reuses recordings by RecordingId |
| runs | Runs::run_learner_code | Course, PackageId, part, code folder | LearnerRun: result, RecordingId | LabUnavailable, ContainerToolMissing, NotAPracticalPart | Never shows the reference run in its place |
| runs | Lab::run | RunSpec (image, command, mounts, limits, network) | RunResult (exit, output, files) | LabUnavailable, ContainerToolMissing | The port that ContainerLab and the fake fill |
| engine | run_package | Context, PackageId | Outcome: Delivered(version), Ready, or Paused(kind, until) | None: a bug before commit becomes an engine-fault pause; after commit, a failed tailoring step is dropped | Commits every step before the next; reruns only the interrupted step; after commit, always ends Delivered |
| engine | Clock::sleep_until | Time | Nothing | None | The port that SystemClock and the fake fill |
| forge api | start_package | Course, PackageId, remake | PackageStatus | CourseDataError, UnknownPackage | Sets `requested` and starts the background job, returning at once. A ready package is admitted and committed; a package still preparing commits by itself when ready. Repeating it returns the running job's status |
| forge api | package_status | Course, PackageId | PackageStatus | UnknownPackage | Reads only |
| forge api | pause_package, resume_package | Course, PackageId | PackageStatus | NotInProgress | Pause stops the background job and closes its open job as stale, so a late reply is refused; the step reruns on resume; repeating either changes nothing |
| forge api | list_packages | Course | Package summaries | None | Reads only |
| forge api | read_package | Course, PackageId | The current version's document and page paths | NotDelivered | Reads only |
| forge api | run_my_code | Course, PackageId, part, code folder | LearnerRunStatus: running, or done with the page path | The runs errors | Writes only learner-runs/; repeating it with the same code returns the same run |
| forge api | next_job | Course, the MCP server's window id, the window's tool | JobTicket, or wait (seconds to ask again), or done | None | Changes state: takes a lease. Waits up to 50 seconds for a job before answering wait; answers wait, never done, while any requested package is still preparing or committed, even between two jobs; done only when every requested package is delivered or paused by the learner; a repeat from the same window returns the lease it holds |
| forge api | submit_job | Course, job id, reply | Accepted, Refused (the shape error), or Stale | UnknownJob | The same reply bytes sent again return the first result; after a refusal, a different reply is the next try, and a second refused try closes the job, which the engine posts fresh; after acceptance, every submit answers accepted |
| forge api | resume_unfinished | Course | Restarted packages | None | Internal, not an operation: runs whenever forge starts; restarts every in-progress package and every automatic pause with no live job; a restarted job waits for its stored wake time; a learner's pause stays |

The nine operations, their MCP tools and their commands come from one list; the rules follow below.

**One agent step** crosses agents, the job files, the forge skill in the learner's window, and package:

```mermaid
sequenceDiagram
    participant E as engine (background job)
    participant A as agents (FileDesk)
    participant M as forge mcp
    participant S as forge skill in the learner's window
    participant H as fresh helper
    participant P as package
    E->>A: run(Review Theory, snapshot)
    A->>A: make the staging folder, copy the read-only inputs
    A->>A: write the input manifest, run the leak scan
    alt accepted text found
        A-->>E: LeakFound
        E->>P: apply(Paused: engine fault, logged for us)
    else clean inputs
        A->>A: post the job (job.json), then poll through Clock
        S->>M: next_job
        M->>A: desk::take, lease for this window
        M-->>S: ticket: job id, role, staging folder, brief, reply schema
        S->>H: start, in the staging folder, with only the brief
        H-->>S: reply
        S->>M: submit_job(job id, reply)
        alt wrong shape
            M-->>S: refused, with the shape error
            S->>H: fix the reply
            H-->>S: reply in the right shape
            S->>M: submit_job(job id, reply)
        end
        M-->>S: accepted
        A-->>E: SessionOutcome, with usage read from the tool's local log
        E->>P: apply(Session outcome)
    end
    Note over A: taken but no reply in 30 minutes, or refused twice: close as stale, post fresh
```

**Start, pause and resume** cross forge, files and engine:

```mermaid
sequenceDiagram
    participant L as Learner's AI tool window, with the forge skill
    participant M as forge mcp
    participant J as forge job (background)
    participant P as package
    L->>M: start_package W03
    M->>J: spawn, detached
    M-->>L: started
    J->>J: take the course lock
    loop each step
        J->>P: next_action, then apply(outcome)
    end
    loop while the package needs a model
        L->>M: next_job, run the helper, submit_job
    end
    Note over L,J: window closed or plan limit: the job waits; status says "waiting for your AI tool"
    L->>M: after "continue", next_job again
    L->>M: package_status W03
    M->>P: status (no lock)
    M-->>L: delivered, with the page's path
```

### API and MCP rules

The internal API is the only way into the engine. The MCP server and the command line are two thin doors onto it.

**One list.** `forge::api` holds one table of operations. The MCP tools and the commands are built from it, so
the three can't drift. A repository test fails if an operation lacks its tool or command, or if their input
shapes differ.

| Operation (API and MCP tool) | Command | Reads or changes | Safe to repeat | Talks to AI services | Returns within |
| --- | --- | --- | --- | --- | --- |
| start_package | forge start-package W03 [--remake] | Changes: starts the job | Yes: a second call returns the running job's status; a delivered package stays delivered unless remake is set | No; its model steps wait as agent jobs | 5 seconds |
| package_status | forge package-status W03 | Reads | Yes | No | 2 seconds |
| pause_package | forge pause-package W03 | Changes: stops the job and closes its open agent job | Yes: pausing a paused package changes nothing | No | 5 seconds |
| resume_package | forge resume-package W03 | Changes: starts the job | Yes: resuming a running package changes nothing | No; its model steps wait as agent jobs | 5 seconds |
| list_packages | forge list-packages | Reads | Yes | No | 2 seconds |
| read_package | forge read-package W03 | Reads | Yes | No | 2 seconds |
| run_my_code | forge run-my-code W03 --part 2 --code ./my_code | Changes: writes learner-runs/ | Yes: the same code and part return the same run | No; the lab has no internet | 25 seconds, then "running"; calling again returns the result |
| next_job | forge next-job | Changes: takes a lease on the oldest open job | Yes: the same window gets the lease it holds | No; the engine never calls a model | 50 seconds, then "wait" |
| submit_job | forge submit-job JOB --reply reply.json | Changes: keeps the reply, or refuses it | Yes: the same job answered again returns the first result | No | 10 seconds |

`forge mcp` starts the MCP server, and `forge job` (hidden) is the background job; neither is an operation.

**MCP marks.** Each tool carries the MCP hints that match the table: readOnlyHint for the three reads,
idempotentHint for all nine, destructiveHint false for all nine (nothing is ever deleted; a remake keeps the
old version), and openWorldHint false for all nine, because the engine reaches no outside service.

**The forge skill.** The learner opens the forge window in the desk folder (FORGE_DESK_DIR), never in the course,
in the tool's normal sandbox or permission mode. The skill tells the window to loop: next_job with its tool's name;
on a ticket, start a fresh helper
(a subagent) with only the ticket's helper_message, which names its brief and staging folder, so the window never
reads a brief; write nothing else, and continue the named earlier
helper when continue_helper is set and the tool allows; submit_job with its reply; on refused, ask the same helper
to fix it once; on stale, or on a second refusal, drop the reply and call next_job again; on wait, call again; on
done, stop. On a tool error such as a plan limit, it stops and tells the
learner to say "continue" later. The skill never edits package files itself. The desk's Stop hook runs
`forge stop-check`, which keeps the window going while a started package moves, once per move; it remembers the last move per course and window, by the hook's session id.

**Inputs.** Every input is a Rust struct with its JSON Schema made by schemars, and unknown fields are rejected.
Each value is checked once, at the door, before the API sees it; a reply's role shape is the one exception, checked
inside submit_job under the job's lock, so every refusal is counted:

| Input | Rule |
| --- | --- |
| course | Optional; FORGE_COURSE_DIR when absent; must be a course folder that loads |
| package | Parsed into a PackageId from the course's curriculum |
| remake | Optional; false when absent |
| part | One of that package's Practical parts |
| code | An existing folder outside the course's package folders and outside the private folder; read only, never changed |
| job_id | A SessionId that exists in one of the course's packages |
| tool | claude-code or codex: the window's own tool, given by the skill to next_job |
| reply | A JSON object under 64 KB at the door; its role's reply schema and its files in the job's staging folder are checked inside submit_job |

**Replies.** Every reply has a fixed shape (MCP structured content with its output schema) plus one short
plain-English line the AI tool can show the learner. Replies carry file paths, phases, counts and times, never
document text, so a status check costs the learner's plan almost nothing. A reply stays under 4 KB.

| Reply | Fields |
| --- | --- |
| PackageStatus | package, phase (preparing, paused, ready, committed, delivered), requested, step name, step number, order and round, tailoring attempt, paused until, the reason for a pause, usage share if known, versions, current page path, message |
| Package summaries | One line per package: id, phase, current version |
| Read result | Version, the three document paths, the reading page path |
| LearnerRunStatus | running or done, the run's id, passed or failed, the learner-run page path, message |

**Errors.** A tool that fails returns an MCP tool result marked as an error, with one shape: a stable code, a
message of at most two sentences, and what the learner can do. A broken MCP request or an unknown tool gets the
protocol's own error. Errors never carry stack traces, private-folder paths or document text; a bug returns
`engine_failure` with the log file's path.

| Code | When | What the learner can do |
| --- | --- | --- |
| unknown_package | The id isn't in the curriculum | Pick an id from list_packages |
| course_data_error | The course folder doesn't load | Fix or re-import the named file |
| not_delivered | read_package before delivery | Check package_status |
| not_in_progress | pause_package on a ready, committed or delivered package; a committed package can't pause, because delivery needs no model | Nothing needed |
| not_a_practical_part | run_my_code with a wrong part | Pick a part from the Practical |
| lab_unavailable, container_tool_missing | The lab can't run | Start Docker or Podman |
| engine_failure | A bug | Nothing; the owner reads the log |

**Long work.** No call waits for a package. start_package and resume_package start the background job and return;
the AI tool follows progress with package_status. Several AI tool windows may each run an MCP server at once; they
share nothing but the course folder. Reads need no lock; every change to a package goes through the job, which
holds the course lock. pause_package signals the job that holds the lock.

**Transport and safety.** MCP runs over standard input and output only, with no network port, in V1. The server
offers tools only: no resources, prompts or sampling. Standard output carries only MCP messages; logs go to
standard error and the package log. The server names its version in its MCP handshake.

**Changing the API.** Operation names and fields are a public face that the forge skill and learners' AI tools
depend on. Adding an optional input or a reply field is allowed. Renaming or removing a tool or a field, or
changing what one means, is a parallel change: add the new one, mark the old one as deprecated in its
description, and remove it a release later. schemas/mcp-tools.json holds every tool's generated input and reply
schemas; CI fails when it differs from a fresh build, so every change to the public face is seen in review.

**Inside forge.** The mcp and cli modules call only `forge::api` and `forge::settings`; they never touch package
files, the engine or the agents directly. A repository test checks their imports.

## 7. Errors, logs, and settings

### Errors

Rust returns `Result` everywhere. Each crate has one error enum made with thiserror; only the `forge` binary
uses anyhow, at its top. A panic means a bug.

**After commit, nothing pauses.** Every pause in the tables below happens only in preparation. In a committed
package, any error from agents or runs, including a failure to make the AI tool or the lab on first use, and a
panic inside a Tailor step, drops that change or ends tailoring, and Deliver runs next. Deliver itself reads only
the package folder and its reserved space.

| Kind | Examples | What the code does | Who sees it |
| --- | --- | --- | --- |
| Bug | next_action reaches an impossible state; apply gets an outcome for a different action | Panics; the job catches it at its top, records an engine-fault pause for that step, and logs the full error | The learner sees "Paused: forge hit a fault and retries in 10 minutes; logged for the owner"; the log holds the details |
| Expected failure | A job nobody answers in time, a lab service down, a wrong-shape reply, a failing test | Returns a named error or a job state; engine decides: reissue, retry, pause, or turn it into a finding | The learner sees "Waiting for your AI tool", "Paused: lab service down", or nothing at all |
| Bad input from outside | Malformed course data, an unknown package id from MCP, a reply that breaks its schema, a corrupt recording | Rejected at the edge, before the core sees it | The learner or owner sees which file or value was wrong |

| Error | Raised by | When | What the caller does | What the learner sees |
| --- | --- | --- | --- | --- |
| CourseDataError | course | A course file is malformed at load or import | forge stops; nothing runs on bad data | "Course data error in FILE: REASON" |
| UnknownPackage | course | An id isn't in the curriculum | forge api returns it | "No package W99 in this course" |
| Locked | files | Another job holds the course lock | forge api says a job is running | "W03 is already being made" |
| DiskFull | files | A write fails for space | engine pauses | "Free some disk space" |
| Io | files, course, package | Any other read or write fails, such as a permission error | engine pauses with the path; the step reruns on resume | "Can't write FILE: REASON" |
| PackageDataError | package | state.json or another package file is unreadable or has an unknown schema | engine pauses it as an engine fault; it never guesses | "Paused: package data unreadable; forge retries" |
| OutcomeRejected | package | An outcome doesn't match the next action | engine treats it as a bug | "Paused: forge hit a fault" |
| A job nobody takes (job state, not an error) | agents | No window is open, or the window is at its plan limit, signed out, or offline | engine keeps waiting; before commit the package stays Preparing; after commit the job is closed at the deadline | "Preparing; waiting for your AI tool. Open it and say continue" |
| A taken job unanswered (job state) | agents | FORGE_JOB_MINUTES pass after next_job took it | agents closes it as stale and posts it fresh with the next attempt number; a late reply is refused | Nothing |
| WrongShape | agents | submit_job refused a reply twice, then twice again on the fresh job | engine pauses the step as an engine fault and retries; in tailoring, the change is dropped | Nothing, then "Preparing; paused: forge hit a fault" |
| DeadlinePassed | agents | Tailoring's deadline arrives with a job open | the job is closed as stale and Deliver runs | Nothing |
| UnknownJob | forge api | submit_job names a job id that doesn't exist | returns it to the skill | "No such job; ask for the next one" |
| LeakFound | agents | An input holds the target week's accepted text | engine pauses the step as an engine fault; nothing is sent | "Paused: forge hit a fault" |
| PrivateCorpusMissing | agents | A proof course has no readable accepted text for the target week | engine pauses before any job is posted | "Paused: the accepted-weeks folder is missing" |
| ContainerToolMissing | runs | Neither Docker nor Podman answers | engine pauses before any run | "Please install or start Docker or Podman" |
| LabUnavailable | runs | A lab service won't start after one restart | engine pauses | "Lab service postgres won't start" |
| BadRecording | recording | A recording is missing or corrupt | runs records it again once; then engine reruns the step that made the code | Nothing |
| A check panics | checks | A bug inside one check | run_all turns it into a failed report; engine reruns Check once. In preparation, a second crash is an engine-fault pause; in tailoring, that change is dropped | Nothing, then "Preparing; paused: forge hit a fault" |
| PageFailed | page | build finds the assembled page missing a visualization or breaking the policy | Each page finding becomes a normal numbered finding and goes through fixing; delivery never happens without a VerifiedPage | Nothing |
| NotDelivered, NotInProgress, NotAPracticalPart | package, forge, runs | The learner asks for something the phase or package doesn't allow | forge api returns its error code | "W03 isn't delivered yet" |

The linter and a repository rule block empty error arms, `let _ =` on a Result, `unwrap` and `expect` outside
tests, and `todo!` in product code. Every error variant above has its own test (step 9).

### Logs

`forge` logs with the tracing crate as JSON lines. The background job writes to the package's log.jsonl (new in
this design; see the folder map change). The MCP server writes to standard error only, because standard output
carries MCP messages; a test fails if anything else reaches standard output.

| Log field | Sample value | Why it is there |
| --- | --- | --- |
| time | 2026-11-20T07:00:03Z | Puts events in order |
| level | warning | Filters by importance |
| event | job_reissued | One fixed name for each kind of event |
| module | agents | Shows where it happened |
| package | W03 | Ties lines to a package |
| step | 7 | Ties lines to a step and its commit |
| session | 0007-reviewer-theory-a2 | Ties lines to a job's records |
| duration_ms | 812000 | Feeds the speed column of the design's monitoring table |
| input_tokens, cached_tokens, output_tokens | 41200, 30100, 2100 | Feeds the usage ledger and T2 |
| error | WrongShape | Groups failures by kind |

| Level | Use it for | Sample event |
| --- | --- | --- |
| error | An engine fault, or a pause only the learner can fix | engine_fault, lab_unavailable |
| warning | A failure the engine handled | job_reissued, reply_refused, check_rerun, lab_service_restarted |
| info | One line per step | step_committed, job_posted, job_taken, job_answered, package_paused, package_certified, admission_refused, package_committed, tailoring_change_dropped, version_delivered |
| debug | Details for fixing a bug, off by default | brief_size, manifest_files |

| Never log | Log this instead |
| --- | --- |
| Brief, reply or document text | Its hash and size |
| The learner's profile values | That the profile was read |
| Accepted text, or any line of it | The leak scan's result and the file's name |
| The AI tool's login files or environment | The tool's name and version |

### Settings

Settings come from `~/.config/curriculum_forge/settings.toml`, and each can be overridden by an environment
variable. One module, `forge::settings`, reads and checks them all at startup and stops with the bad name if any
is wrong. The engine never holds a secret: the AI tools keep their own logins. There is no tool, model or effort
setting: the learner's window and its helpers use the window's own model, except that FORGE_JUDGE_AGENT can name a
helper type the AI tool defines, which then takes the judging jobs.

| Setting | What it holds | Value in the example file | Secret | Required |
| --- | --- | --- | --- | --- |
| FORGE_COURSE_DIR | The course folder used when a command names none | ~/courses/ai-engineering | No | Yes |
| FORGE_CONTAINER_TOOL | auto, podman or docker | auto | No | No; auto |
| FORGE_DESK_DIR | The desk folder: the forge window opens here, and every staging folder lives here, outside every course and the private folder | ~/.local/share/curriculum_forge/desk | No | No; that path |
| FORGE_JOB_MINUTES | How long a taken agent job may go unanswered before it is posted fresh | 30 | No | No; 30 |
| FORGE_TAILOR_MINUTES | Tailoring's deadline after commit, written once into commit.json | 60 | No | No; 60 |
| FORGE_TAILOR_DISK_MB | The most disk tailoring may use; it never touches the delivery reserve | 200 | No | No; 200 |
| FORGE_PRIVATE_DIR | The owner's accepted weeks and calibration folder, for the leak scan and calibration only | Left empty | No | Required for a proof course (course.json marks it); without it a proof package pauses before any job. Other courses have no accepted text to scan |
| FORGE_LOG_LEVEL | Lowest level written | info | No | No; info |
| FORGE_JUDGE_AGENT | The helper type a window starts for review, close and second-review jobs, defined in the AI tool's own settings with its model and effort (Codex: an agent role, such as one on GPT-6.1 Sol at xhigh) | Left empty | No | No; judging jobs use the window's model |

Course-level choices (study days, hours, the learner's computer, lab limits) live in the course folder, not in
settings.

## 8. Names and code style

| Business word | Code name | Words to avoid |
| --- | --- | --- |
| Course | Course, course | curriculum (that is the plan), subject |
| Package | Package, PackageId | week, unit, lesson |
| Document (Theory, Practical, Answers) | Document, DocumentKind | doc, file, page |
| Concept | Concept | chunk, block |
| Part (of a Practical) | Part | section, exercise |
| Finding (frozen, it becomes a condition) | Finding, Condition | issue, problem, defect |
| Closure (judging a repair) | Closure | re-review, recheck |
| Reviewer | Reviewer | judge, critic, grader |
| Package Maker | PackageMaker | writer, generator |
| Coach | Coach | tailor, tutor (the tutor comes later) |
| Session (one agent run) | Session, SessionId | call, run, agent run |
| Lesson code run and its recording | Run, RecordedRun | trace, capture, log |
| Visualization | Visualization, VisualizationType | picture, viz, chart, diagram |
| Learner | Learner | user, student |
| Usage and the five-hour window | Usage, Window | quota, credits, cost |
| Lab and lab service | Lab, LabService | sandbox, environment |
| Version (delivered) | Version | release, revision |
| Staging folder | Staging | sandbox, scratch |

| Thing | Rule | Sample |
| --- | --- | --- |
| Crate | One lowercase word from the module table | package, agents |
| Type | UpperCamelCase noun | RecordedRun, StepOutcome |
| Function | snake_case verb phrase naming the whole job | next_action, record_package |
| Error | An enum per crate, `XxxError`, with variants named for what went wrong | AgentError::WrongShape |
| Yes or no value | Starts with is, has or can | is_judging, has_open_findings |
| Log event | snake_case noun, then a past-tense verb | step_committed, job_reissued |
| Setting | FORGE_ and the area, in capitals | FORGE_JOB_MINUTES |
| Test | The behavior it checks | a_closed_finding_is_never_judged_again |
| TypeScript file | kebab-case, one per visualization type | time-lanes.ts |
| Comment | At most two lines on a function or type; says what it is or why it exists (owner rule) | `/// The one next step for a package, decided from its evidence.` |

| Job | Tool | Rules or settings |
| --- | --- | --- |
| Format (Rust) | rustfmt | Default settings; Rust 1.99.1 pinned in rust-toolchain.toml |
| Lint (Rust) | Clippy, `-D warnings` | Workspace lints: unwrap_used, expect_used, todo, unimplemented, dbg_macro, print_stdout, print_stderr, let_underscore_must_use; tests may unwrap |
| Type check (Rust) | The Rust compiler | Every crate builds with warnings as errors |
| Module boundaries (Rust) | Cargo workspace, plus tests/repo_rules.rs | The table from step 3 |
| Format and lint (TypeScript) | Biome | Recommended rules |
| Type check (TypeScript) | TypeScript, strict on | noUncheckedIndexedAccess on |
| Module boundaries (TypeScript) | dependency-cruiser | No visualization type imports another; no loops |
| Format and lint (Python recorder) | Ruff | Default rules plus BLE001, S110, E722, FIX002 |
| Repository rules | tests/repo_rules.rs | Comment length, no empty error arms, generated schemas current, built script current, check modes backed by A/B results, one list of operations, mcp and cli import only api and settings |

## 9. Tests

| Size | Runs in | May use | Sample |
| --- | --- | --- | --- |
| Small | One process | Memory only | next_action for every row of its table; each check's pass and fail examples |
| Medium | One machine | A temporary folder, real Podman or Docker, headless Chromium, the fakes, a stand-in window (a test MCP client that answers jobs from saved replies) | The whole loop with FakeDesk and FakeLab; the MCP job loop with the stand-in window; a lesson run that tries to reach the internet |
| Large | Real outside services, by hand, in an open window | The owner's AI plans and private folder | T1, T2, T3; a real Codex and Claude Code window taking jobs: helpers stay in staging, continue_helper and usage logs; check calibration against Sol; the proof weeks |

| Module | Small tests | Medium tests | Large tests | Fakes |
| --- | --- | --- | --- | --- |
| files | Hash values | Atomic write killed mid-way leaves the old file; two processes and one lock | None | None |
| course | Parsing each course file, good and bad | Loading the fixture course folder; prior work excludes the target week | Importing the real AI Engineering plans (forge-tools) | None |
| package | next_action rows; condition statuses; closure rules; dependency map; phase changes | apply twice is harmless; apply after a crash; a new version keeps v1 | None | None |
| recording | Parsing; value lookup; truncation | Python recorder output matches the schema | None | None |
| checks | Pass and fail examples for every check; a panicking check becomes a failed report | All judging checks over the accepted weeks they must pass (private folder, skipped when absent) | A/B against Sol on hand-marked texts (forge-tools calibrate) | None |
| page | Escaping; raw HTML off; JSON embedding; the policy text; verify finds a missing visualization | Headless Chromium: a planted script doesn't run; no network request is made | None | None |
| agents | Brief building; manifest; leak scan; reply schema checks; usage parsing from saved Claude Code and Codex session logs | Job files: post, take, lease repeat, submit, the same reply twice, a corrected reply after a refusal, refuse twice, a changed input copy refused, stale after the time limit, stale after the deadline, a late reply refused, submit and expiry racing in both orders, accepted output kept until the step commits | A real Codex and Claude Code window in the desk folder: helpers write only in staging, a write to the course's state.json fails, continue_helper, usage found in the local logs | FakeDesk |
| runs | Run specs: no network, read-only code, limits | Real containers: a run hits its time and memory limits; writes outside the run folder fail; the internet is unreachable; lab services start | GPU lab with a small local model, before the proof weeks | FakeLab |
| engine | None | The whole loop with fakes: delivered with no conditions; delivered after repair and closure rounds; a regression in a diff becomes a new condition; a planted finding blocks delivery and gets fixed (N4); a job nobody takes for hours, then taken, loses no step; a taken job cut off by a plan limit is reissued after its lease ends, a late reply is refused, and after "continue" the package finishes with no finished step lost (N14); the skill sees wait, never done, between two jobs | The five proof weeks (N1, N2) | FakeDesk, FakeLab, FakeClock |
| forge | Settings checks; input checks for every operation; error codes and reply shapes; reply size under 4 KB | MCP over standard input and output with an MCP client: every tool, its hints and schemas; repeated calls change nothing; nothing but MCP reaches standard output; each call returns in its time; resume_unfinished; the stand-in window drives a package from start_package to delivered | Real Claude Code and Codex windows with the forge skill (T3) | FakeLab, the stand-in window |
| web (TypeScript) | Each of the 15 types draws the right marks from a small hand-made recording | The built script matches a fresh build | None | None |

| From the design | Test |
| --- | --- |
| Phase: start | package::starts_preparing_at_setup_and_after_each_delivery, start_package_sets_requested_in_any_phase |
| Phase: pause and resume | package::pause_keeps_the_step_and_resume_returns_to_it |
| Phase: certify, admit, commit | package::ready_only_with_a_certificate_whose_hashes_match, admission_refused_on_a_stale_certificate_goes_back_to_preparing, commit_is_written_once_and_its_deadline_never_moves, a_pause_or_restart_never_resets_the_deadline |
| Phase: tailor and deliver | package::no_error_after_commit_pauses, a_missing_lab_or_window_after_a_restart_still_delivers, an_open_job_is_closed_at_the_deadline, tailoring_never_uses_the_delivery_reserve, delivery_succeeds_on_a_full_disk_after_commit, a_crash_mid_publication_finishes_from_the_prewritten_journal, the_reserve_is_released_only_after_state_is_durable, three_failed_tailoring_attempts_deliver_the_certified_version, no_window_in_tailoring_delivers_at_the_deadline, a_dropped_change_keeps_its_certified_part, a_tailored_version_is_checked_as_a_whole_package, a_dead_tailoring_attempt_counts_as_used, delivery_never_posts_a_job |
| Phase: orders | package::code_failing_after_three_sessions_ends_the_order, a_writer_is_resumed_with_check_failures_at_most_twice, a_condition_open_after_its_third_try_ends_the_order, round_twelve_ends_the_order, the_next_order_rewrites_only_the_named_parts, a_third_order_ending_open_is_an_engine_fault |
| Phase machine, every run | package::model_check: every reachable state with fake agents that pass, fail, go untaken or time out, and a computer that crashes. Properties: only certified bytes are delivered; never more than 3 tailoring attempts or 3 orders; every committed run ends; before commit, every run ends when every job is eventually taken and answered in time; every end after commit is Delivered; commit only with a valid certificate; no change delivered on its author's own verdict (Fable's P1 to P6) |
| Phase: one end | package::the_only_end_after_commit_is_delivered, an_engine_fault_pauses_the_step_and_retries, a_newer_forge_resumes_a_fault_pause_at_once |
| Closure rules | package::closure_judges_only_self_verified_conditions_and_the_diff, a_closed_condition_is_never_rechecked, a_regression_inside_the_diff_becomes_a_new_condition, nothing_outside_the_diff_is_raised, each_closure_starts_from_the_last_repair; agents::closure_continues_the_same_reviewer_helper_or_gives_a_fresh_one_the_frozen_findings |
| Usage flag | package::a_week_over_its_usage_target_is_flagged_not_stopped; agents::usage_is_unknown_when_no_log_matches |
| Phase: remake | package::remake_starts_version_two_and_keeps_version_one |
| Pauses across a reboot | forge::an_automatic_pause_waits_for_its_wake_time_after_a_reboot, a_learners_pause_survives_a_reboot, an_open_job_is_posted_fresh_after_a_reboot |
| Job hand-off | agents::next_job_repeats_the_same_lease, the_same_reply_twice_returns_the_first_result, a_corrected_reply_after_a_refusal_is_judged, a_second_refusal_reissues_the_job, a_changed_input_copy_is_refused, a_late_reply_is_stale, submit_and_expiry_race_in_both_orders, accepted_output_survives_a_crash_before_commit, job_ids_differ_across_packages, a_job_lists_only_manifest_files; forge::next_job_waits_between_two_jobs, the_engine_never_starts_an_ai_session |
| Condition chart, every change | package::open_to_edited, edited_to_self_verified, self_verified_to_closed, self_verified_back_to_open_counts_a_try, open_to_rewrite_after_the_third_try, withdrawal_needs_a_second_reviewer_to_agree, the_repair_session_cannot_close |
| Commit protocol | package::crash_before_the_journal_reruns_the_step, crash_after_the_journal_finishes_the_commit, a_file_outside_the_index_is_ignored |
| Recording inputs | recording::a_changed_fixture_or_argument_changes_the_id |
| Check freshness | package::an_upgraded_check_reruns_on_an_unchanged_document |
| Page before delivery | engine::a_missing_visualization_blocks_delivery |
| Proof course leak guard | agents::a_proof_course_without_its_private_folder_posts_no_job |
| Check records | repo_rules::a_judging_check_has_a_current_record_that_beats_sol, checks::shadow_rules_reach_the_reviewers_brief |
| Phase: a change outside the chart | package::apply_rejects_an_outcome_for_another_action |
| next_action rows 1 to 10 | package::next_action_row_1 to row_10, one test each |
| Dependency map | package::changed_code_makes_its_documents_and_visualizations_stale, changed_practical_makes_answers_stale |
| Every error and job case in step 7 | One test each, such as engine::a_job_nobody_takes_for_hours_loses_no_step, agents::a_late_reply_is_stale |
| Writes that can run twice | One test each, such as package::applying_the_same_step_twice_changes_nothing |
| N4 | engine::a_planted_finding_blocks_delivery_until_fixed |
| N6 | agents::leak_scan_stops_a_job_with_accepted_text |
| N14 | engine::a_taken_job_cut_off_by_a_plan_limit_is_reissued_and_loses_no_step (after the reset, the learner says "continue" once; design.md, Open questions) |
| Reading page security | page_browser::planted_script_does_not_run, page_browser::makes_no_network_request |
| Lab security | runs_containers::lesson_code_cannot_reach_the_internet, cannot_write_outside_its_run_folder |
| One list of operations | repo_rules::every_operation_has_one_tool_and_one_command_with_the_same_inputs |
| Safe repeats at the door | mcp_stdio::start_package_twice_returns_the_running_job, pause_package_twice_changes_nothing, run_my_code_twice_returns_the_same_run |
| Error shape | mcp_stdio::every_error_code_has_the_fixed_shape_and_no_private_paths |
| Changing the API | repo_rules::mcp_tool_schemas_match_the_committed_file |

```text
crates/
  files/      src/lib.rs (unit tests inside), tests/atomic_write.rs, tests/lock.rs
  course/     tests/load_fixture_course.rs
  package/    tests/apply.rs, tests/remake.rs
  recording/  tests/python_recorder_matches_schema.rs
  checks/     tests/accepted_weeks.rs (skipped without FORGE_PRIVATE_DIR)
  page/       tests/ (browser tests live in web/tests)
  agents/     tests/staging.rs, tests/desk.rs, tests/saved_tool_logs/ (Codex and Claude Code session log samples)
  runs/       tests/containers.rs
  engine/     tests/loop_with_fakes.rs
  forge/      tests/mcp_stdio.rs
  testkit/    src/ (FakeDesk, FakeLab, FakeClock, the stand-in window, fixture course builder)
tests/        Cargo.toml (the repo-tests package: an empty lib.rs and an explicit [[test]] target), repo_rules.rs
web/tests/    one file per visualization type; page_browser.spec.ts
runners/python/tests/
```

## 10. Starter files and CI rules

### Starter files

| File | What it holds | Read by | From step |
| --- | --- | --- | --- |
| README.md | What curriculum_forge does, why, how to set it up, where to get help, who runs it | People | 1 |
| AGENTS.md | Commands, the module table, dependency rules, code rules, the comment rule, the check command | Coding agents, including Claude and Codex | 3, 7, 8, 9 |
| CLAUDE.md | One line: read AGENTS.md | Claude Code | 8 |
| Cargo.toml | The workspace, shared dependency versions, workspace lints | Cargo | 3, 8 |
| rust-toolchain.toml | Rust 1.99.1 with rustfmt and Clippy | rustup | 8 |
| deny.toml | Allowed licenses (open-source compatible), banned and duplicate crates, security advisories | cargo-deny | 10 |
| settings.example.toml | Every setting with its example value; no secrets exist | People setting up | 7 |
| .gitignore | target/, web/node_modules/, local settings, any course folder | Git | 7 |
| .gitattributes | Line endings; web/dist marked as generated | Git | 8 |
| .editorconfig | UTF-8, LF, final newline, 4 spaces (2 for TOML, YAML, JSON, Markdown, TypeScript) | Editors | 8 |
| .pre-commit-config.yaml | rustfmt, Biome, Ruff and gitleaks before each commit | pre-commit | 8, 10 |
| check.sh | The one list of checks, in groups: rust, web, python, containers, all | People, agents, CI | 10 |
| .github/workflows/checks.yml | Runs check.sh's groups as parallel jobs | GitHub Actions | 10 |
| .github/dependabot.yml | Monthly grouped updates for Cargo, npm and Actions | Dependabot | 10 |
| .github/pull_request_template.md | The plan task, what changed, how it was checked | People and agents | 10 |
| crates/*/Cargo.toml and src/lib.rs | Each module's public face | Cargo | 2, 6 |
| schemas/ | recording.schema.json, one reply schema per agent job, and mcp-tools.json, all generated from the Rust types | Rust, TypeScript, Python, the AI tools, reviewers of API changes | 5, 6 |
| briefs/ | One instruction file per agent job | agents | 6 |
| web/package.json, package-lock.json, tsconfig.json, biome.json, .dependency-cruiser.cjs | The visualization script's tools | npm | 8 |
| web/dist/forge-visualizations.js | The built script, committed, embedded in forge | page | 6 |
| runners/python/pyproject.toml, recorder.py | The Python recorder, standard library only | uv, lab containers | 8 |
| skill/SKILL.md | The forge skill for Claude Code and Codex: the commands, and the job loop (next_job, a fresh helper, submit_job) | The AI tools | 6 |
| tests/Cargo.toml, lib.rs, repo_rules.rs | The repo-tests workspace member: an empty lib and the repository rules as an explicit test target, so cargo test finds them | cargo test | 3, 8 |
| crates/checks/modes.json | One CheckRecord per check, numbers only; written by forge-tools calibrate | checks, repo rules | 5 |
| runners/python/uv.lock | The recorder's locked test tools | uv | 10 |
| web/.node-version | Node 24, the one version CI and people use | setup-node, people | 10 |

```text
curriculum_forge/
  README.md
  AGENTS.md
  CLAUDE.md
  Cargo.toml
  Cargo.lock
  rust-toolchain.toml
  deny.toml
  settings.example.toml
  check.sh
  .gitignore
  .gitattributes
  .editorconfig
  .pre-commit-config.yaml
  .github/
    workflows/checks.yml
    dependabot.yml
    pull_request_template.md
  agreed.txt
  crates/
    files/  course/  package/  recording/  checks/  page/  agents/  runs/  engine/  forge/  testkit/
  tools/
    forge-tools/
  tests/
  schemas/
  briefs/
  runners/
    python/
  web/
    src/  tests/  dist/
  skill/
  docs/
```

### CI rules

**Where and when.** The code lives in a private GitHub repo (owner, 2026-11-16). Checks run on every pull request
to main, on every push to main, and on demand. Creating the repo is the first task of stage 5's plan, with the
owner's yes at that moment.

**One list.** `check.sh` holds every check, in groups. CI runs one group per job, and people and agents run
`./check.sh all` before pushing, so CI and local checks can't drift. Each group sets its own working folder.

**Pinned tools.** Every tool's version is fixed in a file the repo keeps, so a run today and a run next month
use the same tools.

| Tool | Pinned by |
| --- | --- |
| Rust 1.99.1, rustfmt, Clippy | rust-toolchain.toml |
| Rust crates | Cargo.lock, with `--locked` |
| cargo-deny, gitleaks | An exact version in check.sh, installed by a pinned action |
| Node 24 | web/.node-version |
| npm packages, Playwright and its Chromium | web/package-lock.json, with `npm ci` |
| Python 3.14, Ruff, pytest | runners/python/pyproject.toml and uv.lock, with `uv sync --locked` |
| GitHub Actions | A full commit hash for every action |
| The runner | ubuntu-24.04, never "latest" |

**The jobs.** The jobs run in parallel. Branch protection requires exactly these job names.

| Job | Working folder | Checks, in order | Setup |
| --- | --- | --- | --- |
| rust | repo root | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo deny check`; `cargo test --workspace --locked` (small and medium tests without containers, plus the repository rules) | rust-toolchain.toml; a Cargo cache keyed by Cargo.lock |
| web | web/ | `npm ci`; `npx biome ci`; `npx tsc --noEmit`; `npx depcruise src`; `npx vitest run`; `npx playwright test`; `npm run build`; `git diff --exit-code dist` | setup-node from .node-version; `npx playwright install --with-deps chromium` |
| python | runners/python/ | `uv sync --locked`; `uv run ruff format --check`; `uv run ruff check`; `uv run pytest` | setup-uv; Python 3.14 from pyproject.toml |
| containers (podman) | repo root | `cargo test -p runs --test containers --locked -- --include-ignored` with FORGE_CONTAINER_TOOL=podman | Podman as shipped on ubuntu-24.04; the lab test images pulled by digest |
| containers (docker) | repo root | The same tests with FORGE_CONTAINER_TOOL=docker | Docker as shipped on ubuntu-24.04 |
| secrets | repo root | gitleaks over the whole history | Checkout with full history (fetch-depth 0) |

**Time.** Each job has a 10-minute limit, so the whole run, with its jobs in parallel, stays under 10 minutes.
A job that passes the limit fails; the fix is to speed it up, never to raise the limit quietly.

**The rules CI enforces.**

| Rule | How |
| --- | --- |
| main only changes through a pull request | A GitHub ruleset on main: pull request required; the six jobs above required by name; branch up to date before merging |
| No force pushes or deleting main | The same ruleset; no one bypasses it, the owner included |
| History stays readable | Squash merges only; one plan task per pull request; the title says "Area: what changed" |
| Same tools everywhere | The pinned tools table |
| Least access | The workflow token reads only (`contents: read`); no secrets are stored in the repo or in GitHub |
| No wasted runs | One run per branch at a time; a new push cancels the older run |
| No silent errors | Clippy lints and the repository rules from step 8 |
| The owner's comment rule | The repository rules fail on a function or type comment longer than two lines, in Rust, TypeScript and Python |
| Generated files stay current | Schemas, the MCP tool schemas and the built script are rebuilt and must match the committed files |
| A code check judges only after it beats Sol | The repository rules check every judging CheckRecord: at least 10 texts, right more often than Sol, faster than Sol, and an implementation hash that matches the current code. Changing a judging check's code fails CI until it is recalibrated or set to shadow |
| Secrets never land | gitleaks in pre-commit and in the secrets job (GitHub's own secret scanning isn't free for private repos) |
| Dependencies stay safe and open | cargo-deny on every run; Dependabot monthly, grouped, through the same checks |
| The CI files follow the same rules | Changes to .github/ and check.sh go through the same pull request and checks |

**What never runs in CI.** Large tests use the owner's AI plans and the private folder of accepted weeks, so they
run by hand on the owner's computer: T1, T2, T3, the real Codex and Claude Code window tests, the calibration
against Sol, and the proof weeks. Calibration starts no AI session: `forge-tools calibrate prepare` writes one judge
job per hand-marked text, the delegate runs them with Sol in a visible window that saves each reply with its start
and end times, and `forge-tools calibrate score` scores those saved replies against the checks. Their results are written into docs/plan.md's progress log; calibration writes
only the numbers into crates/checks/modes.json. The private folder never goes to GitHub.

```mermaid
flowchart LR
    pr([Pull request to main]) --> rust[rust]
    pr --> web[web]
    pr --> py[python]
    pr --> cp[containers podman]
    pr --> cd[containers docker]
    pr --> sec[secrets]
    rust --> gate{All six green and up to date?}
    web --> gate
    py --> gate
    cp --> gate
    cd --> gate
    sec --> gate
    gate -->|yes| merge([Squash merge to main])
    gate -->|no| fix([Fix before any other work])
```

## 11. Decisions

| Choice | Door | Note |
| --- | --- | --- |
| One crate per module in a Cargo workspace, with a boundary test | Two-way, but every import follows it | Written |
| package decides the next action from evidence; engine only executes | One-way: resume, tests and the loop all rest on it | Written |
| Findings, reports and verdicts tied to SHA-256 file hashes | One-way: stored files depend on it | Written |
| state.json is the one commit point, with a redo journal | One-way: resume and every reader rest on it | Written |
| A code check judges only with a current CheckRecord that beats Sol | One-way: goal 32 | Written |
| The repo engine's loop, step for step, in small fresh sessions | One-way: the loop, the Reviewer's briefs and the condition data rest on it | Written |
| Preparation ahead, a certificate, admission in code, then commit; tailoring with the certified version as fallback | One-way: the phases, the API's status and the delivery promise rest on it | Written |
| The Rust types are the one source of the recording and reply shapes | One-way: three languages read them | Written |
| Agents never run lesson code; only the engine runs it, in labs | One-way: briefs, usage and security rest on it | Written |
| One list of operations; MCP tools and commands built from it; names and fields change only by parallel change | One-way: the skill and learners' AI tools depend on the names | Written |
| Agent jobs live as job files shared by the MCP server and the background job; the engine never starts an AI session | One-way: the skill, the MCP tools and every agent step rest on it | Written |
| Ports only for the job desk, the lab and the clock | Two-way | Not needed |
| JSON files with a schema number, upgraded on read | Two-way while round 1 has schema 1 only | Not needed |
| The built visualization script is committed and embedded in forge | Two-way | Not needed |
| Hand-run tools in Rust, reusing the engine's crates | Two-way | Not needed |
| CI on a private GitHub repo with a protected main | Two-way | Not needed (owner's choice) |

> **One crate per module, with a boundary test.** Cargo forbids loops between crates and hides private items, so
> most of step 3's rules hold without effort. One test checks the remaining "must not use" rules from cargo
> metadata. The cost is a Cargo.toml per module. The losing option, one crate with private modules, lets any
> module import any other, so the rules would hold only by care.

> **Preparation ahead, then commit, with the certified version as fallback (owner, 2026-11-16).** design.md's
> decision, in code: Ready needs a certificate whose hashes all match; admission is a pure code check; commit.json is
> create-once with its deadline; after commit, next_action has only Tailor and Deliver, and Deliver needs no session.
> The losing option, writing on demand with three attempts, ends withheld when all three fail.

> **package decides the next action from evidence.** The next action is a pure function of what the package
> folder holds: code, recordings, reports, findings, verdicts and usage. A resumed job therefore lands on the
> interrupted step with no saved "where was I" flag that could disagree. The losing option, the engine keeping its
> own step pointer, needed that pointer to stay in sync with the evidence.

> **Findings, reports and verdicts tied to file hashes.** "Clean" holds only for the exact bytes judged. A change
> makes the affected judgements stale through the dependency map, and stale judgements are made again before
> delivery. Changing the hash later means rejudging every stored package.

> **state.json is the one commit point.** A step's files land under temporary names, a flushed journal says what
> they become, and only the renamed state.json makes them real. next_action reads only that index, so a crash
> can never make half a step look done. The losing option, a commit mark beside files that are already visible,
> let a resumed job act on files from a step that never finished.

> **A code check judges only with a current CheckRecord.** Goal 32 says a check replaces the model only when it is
> right more often and faster on the same hand-marked texts. The record keeps the numbers and the code's hash, so
> CI can enforce the rule without the private texts, and any change to the check sends it back to shadow. Rules in
> shadow are listed in the Reviewer's brief, so every rule is always judged by someone.

> **The repo engine's loop, step for step.** The method and its reasons are in design.md's decision note. Code
> enforces it: `next_action` is the only place that orders steps, the repair session's replies can mark a
> condition only edited or self-verified, and only the engine records Closed from a check or the Reviewer's
> verdict.

> **The Rust types are the one source of the recording and reply shapes.** schemars generates the JSON Schemas;
> TypeScript types are generated from them; the Python recorder is tested against them; the AI tools get them as
> reply schemas. Hand-kept copies in three languages would drift.

> **One list of operations.** The API, the MCP tools and the commands share one table, so a learner gets the same
> nine operations whichever door they use, and a test catches drift. Tool names and fields become a public face
> the moment the forge skill ships, so they change only by parallel change, with the generated schema file showing
> every change in review.

> **Agent jobs are files the MCP server and the background job share (owner's ban on headless, 2026-11-16).**
> The background job posts each agent job as files in the job's sessions/ folder and polls them through Clock; the
> MCP server, started by the learner's window, leases and answers them. Every change to a job takes that job's lock,
> and each reissue is a new SessionId, so a late reply can only land on a closed job and is refused. The engine
> never starts an AI session and holds no tool, model or effort setting. The losing option, a socket between the
> MCP server and the job, needs both processes alive at once and loses jobs on a crash; files survive both.

> **Agents never run lesson code.** The Package Maker writes code and tests; the engine runs them in lab
> containers and sends failures back as findings. Lesson code then runs only where the design's security rules
> hold, and every run is recorded. The cost is an extra Fix session when tests fail, which T2 measures. The losing
> option, agents running code in their own tool sandbox, has no lab services and records nothing.

## 12. Review findings

Reviewer: GPT-6.1 Sol at xhigh, in a fresh session, on 2026-11-16. The table shows the results after the fixes.

| Check | Where to look | Result |
| --- | --- | --- |
| Every must-have leads to a module and a public function | Steps 2 and 6 | Pass after fix: delivery now takes only a VerifiedPage from page::build |
| Every kind of data has one owner module | Steps 2 and 5 | Pass after fix: checks owns crates/checks/modes.json |
| The module map has no loops, and the boundary checker rule exists | Step 3 | Pass |
| Every port has at least two adapters | Step 3 | Pass |
| Every lifecycle has a state chart, and every change in it has a test | Steps 5 and 9 | Pass after fix: the finding chart and the restart test added |
| Every write that can run twice has a key that makes it harmless | Step 5 | Pass after fix: recordings keyed by every declared input; the redo journal |
| Every error has a handler and a test | Steps 7 and 9 | Pass after fix: Io, PackageDataError and PrivateCorpusMissing handled; one test per variant |
| No secret appears in the code, the logs, or the repository | Steps 7 and 10 | Pass after fix: the secrets job checks out the whole history |
| Every one-way door has a decision note | Step 11 | Pass |

| Red flag or finding | Fixed or why it stays |
| --- | --- |
| Owner: follow the repo engine's method exactly, made lightweight | Done: the loop above is weekly/run.py's steps 1 to 7 in small fresh sessions; the three-attempt design was replaced (owner, 2026-11-16) |
| 1. Delivery could skip the page check | Fixed: page::build renders and verifies; only it can make a VerifiedPage, and delivery accepts nothing else |
| 2. Crash recovery could act on half a step | Fixed: state.json is the one commit point with a redo journal; readers see only its index |
| 3. Recording reuse could mix different inputs | Fixed: RecordingId covers every declared input; services start fresh from seed data; the same rule for learner runs |
| 4. The judging gate had no checkable contract | Fixed: CheckRecord in crates/checks/modes.json, enforced by CI; shadow rules go to the Reviewer's brief |
| 5. A missing private folder silently disabled the leak scan | Fixed: a proof course pauses before any session without it |
| 6. A reboot could strand a paused package | Fixed: automatic pauses keep their reason and wake time and restart on start; a learner's pause stays |
| 7. Changed checks could reuse old passing reports | Fixed: reports also match the check's implementation hash and the rule data's hash |
| 8. The repository rules had no Cargo target | Fixed: tests/ is the repo-tests member with an explicit test target |
| 9. Lifecycle and error coverage gaps | Fixed: the finding chart, the restart test, and a handler and test for every error variant |
| 10. CI gaps: pinning, setup, time, history, job names | Fixed: the pinned tools table, the jobs table with folders and setup, a 10-minute job limit, full-history secret scan, six required job names, Docker and Podman both tested |
| 30-second reader test: a check's mode | Fixed with finding 4: the record's owner, loading and promotion are now written down |

## Open questions

| Question | Who can answer | Answer or owner's choice |
| --- | --- | --- |
| Each role's model and effort | The window's own; the large window tests (M4) show whether the skill can set a helper's effort | Writers use the window's model and effort; the judging jobs take the helper type FORGE_JUDGE_AGENT names. A Codex agent role with its own model and effort was proven on 2026-11-17 (owner: Sol reviews, Luna writes); the same day the owner moved the writing to Sol at xhigh too, so the window runs on Sol |
| Whether each tool's local logs give a helper's usage by job id | The large window tests (M4) | Carried; usage is recorded as unknown when no log matches |
| Whether a helper in each window stays in its staging folder | The large window tests (M4.5, M10.2) | Carried; the window runs in the desk folder, and both window tests must see a write to the course fail |
| The folder map changes: crates/ instead of src/, plus schemas/, testkit, check.sh, .github/, and log.jsonl in each package folder | Owner | Approved (owner, 2026-11-16); design.md's folder map updated |
| The high-level design now follows the repo engine's method (changed with the owner's yes, 2026-11-16) | Owner | Done in design.md |
| The high-level design is rebased on the repo engine plus Fable's and Astra's research: preparation ahead, certificate, admission, commit, tailoring (owner, 2026-11-16) | Owner | Approved (owner, 2026-11-16), design-2 |
| Goal 20 (up to three ideas per concept, each followed by its code) has no check | Owner | Left out for now (owner, 2026-11-16) |
| Learner results that change a prepared package's fit: handled by tailoring changes, never by holding the certified version | Owner | Carried; round 1 has no learner results |

## Approval

The owner approved this design on 2026-11-16.

Reopened from stage 6 when the owner banned headless sessions; agent steps became jobs the forge skill runs in fresh
helpers inside the learner's open window (owner's choice, 2026-11-16); the doc change approved under the owner's
delegation on 2026-11-16 (low-level-design-2).
The owner raised the Theory concept limit to 500 words, with no minimum, on 2026-11-16 (low-level-design-3).
The owner made the line target a ceiling, never a floor, on 2026-11-17, after W03 passed the token stop rule padding its lessons to reach the floor (low-level-design-4).

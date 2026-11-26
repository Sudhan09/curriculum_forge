# High-level design for curriculum_forge, round 1

Owner: Hari
Date: 2026-11-16
Discovery brief: [brief.md](brief.md) (brief-1)
Pitch: [pitch.md](pitch.md) (pitch-3)
Status: Approved (design-2). First approved on 2026-11-16, then rebased the same day on the repo engine's method
plus Fable's and Astra's research, with the repo's checks added and the folder map from the low-level design.

Round 1 builds only what the five AI Engineering proof weeks need (W03, W08, W13, W20, W25). The grounds and the
owner's 32 goals are in agreed.txt.

## What this design builds on

| What | Where it comes from | Used in step |
| --- | --- | --- |
| Must-haves (18 sessions) | Pitch, Must-haves | 4, 6, 11 |
| Size limit (30 sessions) and stop rules | Pitch | 4, 5 |
| Needs N1 to N17 and quality needs | Brief, Needs and Quality needs | 2, 7 |
| Risky parts and their decisions | Pitch, Risky parts | 8 |
| Limits: $20 plan, Claude Code and Codex, English, private until V2 | Brief, Limits | 5, 7 |
| Privacy need N17 | Brief | 9 |
| Five agents, the loop, warehouses, internal API and MCP, labs in containers | agreed.txt A4 to A6, A16 to A18 | 4 |

## Design drivers

| Quality need | Number | How much it matters | How hard it is | Design driver |
| --- | --- | --- | --- | --- |
| Clean delivery | 0 issues of any size in every delivered package; the owner finds 0 in each proof week (N1, N4) | High | High | Yes |
| Usage | Each proof week uses at most 50% of one five-hour window on a $20 ChatGPT plan with GPT-6.1 Luna (N2) | High | High | Yes |
| Truth of code and visualizations | Every shown output and every visualization value matches a real recorded run (N12, N13) | High | High | Yes |
| Pause and resume | A plan limit mid-week loses 0 finished steps (N14) | High | Medium | Yes |
| Privacy | 0 course or progress files leave the computer, except what model calls need (N17) | High | Low | No: everything runs locally by default |
| Two tools | The forge runs the same on Claude Code and Codex (N15) | Medium | Medium | No: one thin adapter per tool |

## Context map

```mermaid
flowchart LR
    learner([Learner]) -->|"generate package W03", reads packages| tool[AI tool: Claude Code or Codex, with the forge skill]
    tool -->|commands over MCP| sys[curriculum_forge engine]
    sys -->|hands out agent jobs over MCP; never starts an AI session| tool
    tool -->|prompts and replies| model[AI model service, on the learner's plan]
    data[Course data: week plans, templates, tone rules, visualization map, lab setup] -->|read once per course| sys
    sys -->|runs lesson code in containers| labs[Docker or Podman on the learner's computer]
    sys -->|writes the reading page| browser([Learner's web browser])
```

| Outside system | What moves | Direction | Who runs it |
| --- | --- | --- | --- |
| AI tool (Claude Code or Codex) | Learner commands in; agent jobs out to fresh helpers in the learner's open window, and their replies back | Both ways | Anthropic or OpenAI, installed by the learner |
| AI model service | Prompts and replies, through the AI tool, on the learner's plan | Both ways | Anthropic or OpenAI |
| Course data | Week plans, templates, tone rules, visualization map, lab setup | Into the system | The course's author (the owner, for AI Engineering) |
| Container tool (Docker or Podman) | Lab containers: lesson code runs, tests, recorded runs, lab services | Both ways | The learner's computer; Docker Inc. or the Podman project ship it |
| Web browser | The reading page | Out of the system | The learner |

## Chosen structure

One program, `forge`, written in Rust. It holds the internal API, the MCP server, the loop and every check. The
warehouses are plain folders in each course. Agents are not inside the program, and the program never starts an AI
session: headless sessions are banned (owner, 2026-11-16). Each agent job runs in a fresh helper inside the learner's
open Claude Code or Codex window. The forge skill takes the job over MCP, starts the helper with only that job's brief
and staging folder, and the helper hands its reply back over MCP.

```mermaid
flowchart LR
    subgraph forge[forge, one Rust program]
        mcp[MCP server] --> api[Internal API]
        cli[Command line] --> api
        api --> loop[Loop]
        loop --> agents[Agent runner]
        loop --> runner[Code runner and recorder]
        loop --> checks[Checks]
        loop --> page[Reading page writer]
    end
    agents <-->|jobs and replies over MCP| aitool[Learner's open AI tool window: a fresh helper per job]
    runner -->|runs in containers| labs[Lab containers]
    loop --> wh[(Course folder: Research, Design and Package warehouses)]
    page --> wh
```

| Part | What it does | Tools | Where its data lives |
| --- | --- | --- | --- |
| Internal API | The one list of operations: start a package (commits it if ready; otherwise finishes its preparation first), see status, pause, resume, list packages, read a package, run my code; plus two job operations for the forge skill: take the next agent job, and hand in its reply. Everything else calls it | Rust | None of its own |
| MCP server | Offers the internal API's operations as tools to Claude Code and Codex, over standard input and output | Rust, a small MCP server of its own over standard input and output | None |
| Command line | The same operations typed in a terminal, and the background job that runs the loop | Rust | None |
| Loop | Runs each package's fixed steps in order and saves the result of every step before the next starts | Rust | Package Warehouse |
| Job desk | Builds an agent's brief, lists every input in a manifest, scans the inputs for the target week's accepted text, prepares the job's staging folder, hands the job to the forge skill when it asks, checks the reply's shape, reissues a job nobody finished in time, and records each job's usage from the tool's local logs | Rust; the forge skill in the learner's Claude Code or Codex window | Package Warehouse (jobs: manifest, brief, reply, usage) |
| Agent instructions | What each agent must do and how its reply is shaped | Plain Markdown files | Ship with the engine |
| Code runner and recorder | Runs every code sample and test in the containers the course's lab setup names, records the runs that feed visualizations, and replays shown outputs | Rust; Docker or Podman; each lesson language's own recorder (Python's ships as a small Python file) | Package Warehouse (code, runs) |
| Checks | Exact checks in code. forge's own: lines, words (sentence and concept limits), template shape, plan coverage, output replay, visualization values, no accepted text in the inputs. The repo engine's, added (owner, 2026-11-16): taught before used, every exercise answered, no answer leaks, banned content, links, Practical build flow, capstone companion, and its replay rules (given tests on the sealed reference build, hardware code never run). No two checks judge the same thing and none can clash, so the repo's line bands, layout check and word counts are left out; forge's line, word, sentence and concept limits stay. Every code check is A/B tested against GPT-6.1 Sol at xhigh on at least 10 hand-marked texts before it judges (goals 31, 32); until it wins, its item stays with the Reviewer. Judgement starts with the Reviewer, on the repo's eight review areas plus tone | Rust | Package Warehouse (check reports, each tied to the hashes of the files it judged) |
| Reading page writer | Writes each delivered package's local reading page, with its documents and visualizations, and checks the assembled page against the package's visualization manifest before delivery | Rust; a prebuilt script for the visualizations, written in TypeScript | Package Warehouse (delivered) |
| Run my code | Runs the learner's own Practical code in its lab container, records the run, and adds it to that part's visualizations; the reference run is never shown in its place | Rust; the code runner | Package Warehouse (learner runs) |

**How data moves.** The course folder is the only store. A step reads what it needs from the warehouses, does its
work in a staging folder, and the engine commits its result: files are written to a temporary name and renamed, and
the step counts as done only when its commit mark is written. A step can be rerun safely: its rerun overwrites its
own staging folder and nothing else. One lock per course lets only one job run at a time; a second job refuses and
says why. Nothing lives only in memory, so stopping the program loses at most the step that was running, and a
resumed job reruns exactly that step. The loop runs as a background job for every step that needs no model: runs,
checks, the page and delivery. A step that needs a model waits as an agent job until the forge skill in an open
window takes it. Closing the window pauses only those steps; asking for the package again continues from the saved
state.

**Who may write where.** A helper works in its job's staging folder: the skill starts it there and tells it to write
nothing else. Staging folders live in the desk folder, outside the course and the private folder, and the learner
opens the forge window in the desk folder, so the window's own sandbox or permission mode blocks a helper's writes
outside the desk; the window tests prove it. The engine validates only that folder's output, refuses a reply whose
read-only input copies changed, and copies the output into the warehouse. Step state, check reports, recorded runs, findings and delivered versions are
written only by the engine. The Reviewer gets a read-only snapshot of the documents and code, without the writers'
session logs.

**Clean means the final version.** Every check result and every Reviewer judgement is tied to the hashes of the
files it judged. Before delivery the engine recomputes every hash; anything judged on an older version is judged
again by code. The assembled reading page is checked last.

**Built on three sources (owner, 2026-11-16).** The repo engine's method makes each package clean. Fable's and
Astra's research (vault: fable-research.md, astra-research.md) show how delivery is guaranteed, and they reached the
same core on their own: no design can promise that fresh AI writing passes an independent judge within three tries.
So the writing moves ahead of the promise, and the promise starts only once a clean, certified package is in hand.

| Phase | What happens | Can it fail? |
| --- | --- | --- |
| Preparation | Package N+1 is made with the repo engine's method (below) while the learner studies package N; the first package is made during course setup. Nothing is promised yet | Yes, harmlessly: nothing is delivered until a certified version exists |
| Certificate | Written at Accept, for the final file hashes: every check passed, every review area passed by a Reviewer that didn't write the text, every run replays, the page is built and verified. It also binds the brief, the checks' and rules' versions, the previous package's delivered version and the learner profile used | No model is involved |
| Admission | Code only, in seconds: the certificate matches the bytes; the previous package and the rules are unchanged; the lab images are present; the recorded runs replay on this computer; the disk has room | Yes, before the promise: the answer is "still preparing", and preparation redoes what changed |
| Commit | The learner's "generate W03" is accepted. The promise starts, and its deadline is written once; no wait, pause or restart resets it. The certified version is pre-written for publication, with disk space reserved that tailoring can't use | No |
| Tailoring | At most three attempts. The Coach proposes changes from the learner's latest results, each to one part of the certified package. Each change passes every exact check and a fresh Reviewer that didn't write it, and the whole package is checked again (lines, words, taught before used), or it is dropped. Any error, a plan limit, an outage or the deadline ends tailoring; a session running at the deadline is stopped | Yes, harmlessly: a dropped change keeps the certified part, and the change arrives one package later |
| Delivery | The newest fully certified version is published: a hash check and a rename. No model call | Only if the computer or the disk fails |

**The guarantee.** Once committed, a package is delivered within three tailoring attempts, with zero open findings,
and it can't get stuck. This holds for every behaviour of the AI models and the AI plan, on three plain conditions:
the computer eventually stays on, the disk keeps its files, and forge's small delivery code is correct. Fable's
model check covered every possible run (568 states; every end after commit is "delivered"), and Astra's fallback
test agreed (every case with a certified package delivered within three rounds). "Zero issues" means zero open
findings against the frozen checks and review areas; a reader can still form a rule no check knows.

**What stays a probability.** How long preparation takes: 3 to 10 repair rounds a week in the repo, usually 5. It
runs ahead in the background, so it costs time, never quality and never a broken promise. Luna's rates are
unmeasured until T1 and T2.

**Round 1.** The proof weeks have no learner results, so tailoring has nothing to change and the certified package
is delivered as it is. Preparation's usage counts toward each week's usage (N2), as Astra requires.

**The repo engine's method, made lightweight.** forge prepares every package with the repo engine's loop
(weekly/run.py, steps 1 to 7), which accepted 30 of 30 weeks. Its first reviews found about 16 findings a package
(Theory about 22, Answers about 12). Its cost came from one huge session rereading about 530,000 tokens at every
step, so forge keeps the method and replaces only that.

| Step | The repo engine | forge |
| --- | --- | --- |
| 1. Plan | Freezes the brief: the week plan, its sources, the previous week's acceptance and the writer's instructions, hashed | The same, in the package folder |
| 2. Write | One main session writes everything, with the whole history in context; before it finishes, it runs the validator and fixes every failure | Package Maker in small fresh sessions: the code and its tests first, then one session per document, each with only its brief. After each session hands in, the engine runs the exact checks on its files and resumes that session with every failure, at most twice; anything still failing becomes a condition at Examine |
| 3. Examine | The validator and ONE independent reviewer, at the same time, on the committed candidate; the reviewer judges eight areas with evidence | The same: every exact check in Rust, and one Reviewer in a fresh read-only session on the same eight areas plus tone |
| 4. Merge | Every finding and failed check frozen as a numbered condition | The same |
| 5. Repair | The writer fixes every condition and marks it edited, then self-verified with evidence; it can't close its own | The same, in a fresh Package Maker session with the whole package in view |
| 6. Close | The validator reruns; the SAME reviewer judges only the self-verified conditions against the repair's diff; a regression or unrelated change inside the diff becomes a new condition; a closed condition is never rechecked; a condition still open after 3 tries is reported | The same; the Reviewer's session is resumed, so it reads only the diff. A condition still open after 3 tries is never reported: the part it names is rewritten from scratch in a fresh order |
| 7. Accept | Written once every condition is closed and the validator passed this exact commit, with a manifest of every file's hash | The same, then the page is built and verified and the certificate is written: the package is ready |

Steps 5 and 6 repeat until every condition is closed, each round looking only at the last repair's diff. An order
(one pass of steps 1 to 7) has at most 12 rounds; the repo's most was 10. A condition still open after its third
try, or any condition open after round 12, ends the order, and the parts they name are rewritten from scratch in
the next order. The repo reached this once in 30 weeks (it reported a duplicate to the owner); forge rewrites
instead and never asks the owner. A package gets at most 3 orders. A third order that still ends open is an engine
fault: preparation pauses for us to fix it, and nothing was promised. Fable's simulation never needed a fourth
order at the repo's rates. A withdrawal (the Reviewer retracting its own condition) counts only when a second fresh
Reviewer agrees (owner, 2026-11-16). Every count above only falls, so preparation ends as long as windows keep
taking its agent jobs and answering them in time; waiting for a window spends none of these counts, and a
committed package always ends at its deadline.

### Main sequence

The most important use: the learner asks for the next week. Preparation already ran in the background while the
learner studied W02.

```mermaid
sequenceDiagram
    participant L as Learner
    participant T as AI tool with the forge skill
    participant F as forge engine
    participant W as Course folder
    participant A as Fresh helpers in the learner's open window, on the learner's plan
    participant R as Code runner
    Note over F,A: Preparation of W03, while the learner studies W02
    F->>W: read W03's plan, templates, tone rules, visualization map, and W02's real work
    F->>A: Package Maker builds the week's code
    F->>R: run the tests, record the runs
    F->>A: Package Maker writes Theory, Practical, Answers, fixing every check failure before handing in
    F->>A: Coach tailors to the learner's profile
    F->>A: Reviewer examines the committed package, in a fresh read-only session
    A-->>F: findings, frozen as numbered conditions
    F->>A: Package Maker repairs every condition, with the whole package in view
    F->>A: the same Reviewer judges only those conditions and the repair's diff; every check reruns
    F->>W: accept, build and verify the page, write the certificate: W03 is ready
    Note over L,F: The learner asks
    L->>T: generate package W03
    T->>F: start_package W03 (MCP)
    F->>F: admission, in code: certificate, previous package, rules, labs, disk
    F->>W: commit: the promise starts, its deadline written once
    F->>A: tailoring, at most 3 attempts: Coach changes from the latest results, each judged by a fresh Reviewer
    F->>W: deliver the newest certified version and its reading page
    T->>F: status W03 (MCP)
    F-->>T: delivered, with the reading page's location
    T-->>L: W03 is ready
```

If W03 isn't ready when the learner asks, the same command finishes its preparation first, then commits and
delivers by itself; status shows "still preparing" meanwhile (N3). Every arrow to A is an agent job: the forge skill
takes it with next_job, runs it in a fresh helper, and hands in the reply with submit_job, in a loop until the
package is delivered. In round 1, preparation starts with start_package, while the learner's window is open.

### Data

| Data | Lives in | Owner part | Copies | Which copy wins |
| --- | --- | --- | --- | --- |
| Learner profile and settings | Course folder root | Command line (set by the learner) | None | Not needed |
| Skills and sources | Research Warehouse | Scout (empty in round 1) | None | Not needed |
| Week plans, templates, tone rules, visualization map, lab setup | Design Warehouse | Imported once from course data | The course data it came from | The Design Warehouse, once imported |
| A package's step state, drafts, code, runs, check reports, findings, session records, usage log | Package Warehouse, that package's folder | Loop | Only the latest draft; no draft history | Not needed |
| A package's certificate, admission record, commit record and tailoring attempts | Package Warehouse, that package's folder | Loop | None | Not needed: a certificate counts only while every hash it binds matches |
| Delivered versions and their reading pages | Package Warehouse, delivered/v1, v2 and so on | Loop | Every delivered version is kept; a remake after the owner's findings adds a new version | The "current" mark points to the newest |
| The learner's own Practical runs | Package Warehouse, learner-runs folder | Run my code | None | Not needed |
| Prior real work for the proof weeks | Design Warehouse, prior folder (test course only): accepted packages, reference code, contracts and the taught-topic index of earlier weeks | Imported once by a hand-run tool | The owner's accepted weeks | The import; each proof week sees only the weeks before it, never its own |
| Agent instructions | The engine's install folder | The engine | None | Not needed |
| The 30 accepted weeks and calibration evidence (hand-marked texts, A/B results) | A private folder on the owner's computer, outside the repo and every course; never copied into a staging folder or a container | Tests and calibration only | None | Not needed |

## Losing structure

```mermaid
flowchart LR
    m[MCP server] --> o[Orchestrator service]
    o --> q[Job queue]
    q --> w1[Agent worker]
    q --> w2[Runner worker]
    o --> db[(Database)]
    web[Web server] --> db
```

| Check | Chosen: one program | Losing: several services |
| --- | --- | --- |
| Meets the design drivers | Yes. Every step's result is saved in plain files before the next starts | Yes, with more moving parts that can fail |
| Things to run and watch | One program and one course folder | Five services, a queue and a database |
| Cost per month | $0 beyond the learner's AI plan | $0, but each learner installs and runs far more |
| Change later | It can split along its module lines | Merging services back is a rewrite |
| Fits the team | Yes: one owner, one global learner base installing it themselves | No |

The services structure lost because it adds things to install and run on every learner's computer, for no
driver it meets better. It is the shape that grew study_master.

## Tools

| Part | Tools | Proven or new | Why this one |
| --- | --- | --- | --- |
| Engine, internal API, loop, checks | Rust (1.99, installed), Cargo | New to this project | The owner asked for the most efficient language for each part; one fast program with nothing else for a learner to install |
| MCP server | A small MCP server of forge's own: JSON-RPC lines over standard input and output, for initialize, ping, tools/list and tools/call | New to this project | It lives inside the same program and shares its core. The official kit (rmcp) was dropped in the build (2026-11-16): it adds about 65 crates and an async runtime for a few tools over one pipe, and its macro crate pulls versions newer than the two-week rule allows. The MCP tests and the real-window tests keep it honest; switching to the kit later stays a two-way change |
| Agents | Fresh helpers (subagents) inside the learner's open Claude Code or Codex window, started by the forge skill, with a reply shape per agent | Newer | Headless sessions are banned (owner, 2026-11-16); a window's own helpers still give each agent a small fresh context on the learner's plan |
| Model for the proof weeks | GPT-6.1 Sol at xhigh takes every job, writing and judging: the window runs on Sol, so its helpers do too, and the judging jobs keep their helper type, on the owner's Codex credits (the account has no $20 plan; plan, section 9) | Proven | The owner's choice (brief); the owner moved judging to Sol on 2026-11-17, after Sol found 34 problems Luna's Reviewer had passed in a delivered week, then the writing too, after Luna wrote W03's code nine times without a clean run |
| Lab containers | Docker, or Podman (installed on the owner's machine), through the same command-line calls and images | Proven | Same lab on Windows, Mac and Linux for the global launch; each run isolated with no internet, limited folders, time and memory (owner, A18) |
| Python run recorder | A small Python file using Python's own monitoring hooks | Proven | Records calls, values and timings without changing the lesson code |
| Reading page visualizations | TypeScript, compiled once into one script that ships with the engine; drawn as SVG | Proven | Browsers run JavaScript; learners never install Node |
| Storage | Plain JSON and Markdown files | Proven | The warehouses are folders by agreement; files are easy to read, back up and resume from |
| Lab images for AI Engineering | Python 3.14, Postgres, llama.cpp with small models, as container images named in the course's lab setup | Proven | Same tools that made the accepted weeks |

### Where each part runs

```mermaid
flowchart LR
    subgraph pc[Learner's computer]
        tool[AI tool window with the forge skill] -->|MCP over stdio: commands, next_job, submit_job| forge[forge]
        tool -->|starts| sessions[Fresh helpers inside the window]
        forge -->|Docker or Podman| labs[Lab containers]
        forge --> folder[(Course folder)]
        browser([Browser]) -->|opens the file| folder
    end
    sessions -->|HTTPS, the learner's login| cloud[AI model service]
```

## Folder map

The repository:

```
curriculum_forge/
  Cargo.toml
  Cargo.lock
  README.md
  AGENTS.md
  agreed.txt
  check.sh
  .github/
  crates/
    files/
    course/
    package/
    recording/
    checks/
    page/
    agents/
    runs/
    engine/
    forge/
    testkit/
  schemas/
  briefs/
  runners/
    python/
  web/
  skill/
  tests/
  tools/
  docs/
```

| Folder | What belongs here |
| --- | --- |
| crates/forge | The internal API, the MCP server, the command line, the background job and settings |
| crates/engine | The loop: runs each action and commits its outcome |
| crates/package | A package's phases, conditions, certificate, versions and next action |
| crates/agents | Building briefs and input manifests, scanning inputs for accepted text, preparing staging folders, handing jobs to the forge skill and taking their replies, checking replies, reading usage from the tools' local logs |
| crates/runs, crates/recording | Running lesson code in lab containers, starting lab services, recording and replaying runs; the recording format |
| crates/checks | Every code check, each with its passing and failing examples in its tests |
| crates/files, crates/course | Safe writes, hashes and the course lock; loading and checking a course's data once. Each warehouse is owned by the module that owns its data |
| crates/page | Writing a delivered package's reading page, safely escaped, and checking it against its visualization manifest |
| crates/testkit | Fakes and fixture courses, used only by tests |
| schemas | Data shapes generated from the Rust types: recordings, agent replies and MCP tools |
| check.sh, .github | The one list of checks, and the CI that runs it |
| briefs | One instruction file per agent and step |
| runners/python | The Python run recorder |
| web | The TypeScript source of the visualizations and its built script |
| skill | The forge skill for Claude Code and Codex |
| tests | Tests that run the whole engine, with a fake AI tool |
| tools | Scripts run by hand, never by the engine, such as importing the AI Engineering week plans and the proof weeks' prior real work |
| docs | The brief, pitch, design docs, plan and status file |

A course folder, on the learner's computer and never in the repository:

```
<course>/
  course.json
  research/
  design/
    curriculum/
    templates/
    tone/
    visualizations/
    labs/
    prior/
  packages/
    W03/
      state.json
      sessions/
      drafts/
      code/
      runs/
      learner-runs/
      checks/
      review/
      certificate.json
      commit.json
      tailoring/
      usage.json
      log.jsonl
      delivered/
        v1/
        current
```

| Course folder path | What belongs here |
| --- | --- |
| course.json | The learner's profile and settings |
| research/ | The Research Warehouse: skills, sources and findings (empty in round 1) |
| design/curriculum, templates, tone, visualizations, labs | The Design Warehouse: week plans, package templates, tone rules, the visualization map, lab images and limits |
| design/prior | Test courses only: earlier weeks' real work for the proof weeks |
| packages/W03/state.json | The package's step state and commit marks |
| packages/W03/sessions/ | One folder per agent job: its input manifest, brief, reply and usage (engine-written) |
| packages/W03/drafts, code | The latest draft of the documents and the week's code |
| packages/W03/runs, learner-runs | Recorded runs of the week's code, and of the learner's own Practical code |
| packages/W03/checks, review | Check reports and Reviewer findings, each tied to file hashes |
| packages/W03/certificate.json, commit.json | The certificate written at Accept; the commit record with its deadline, written once |
| packages/W03/tailoring/ | One folder per tailoring attempt: the Coach's changes, their checks and the Reviewer's verdicts |
| packages/W03/usage.json | Usage of every attempt, summed across resets |
| packages/W03/log.jsonl | The background job's log for this package, one JSON line per event |
| packages/W03/delivered/v1, current | Each delivered version with its reading page; "current" marks the newest |

Agent staging folders live in the desk folder (FORGE_DESK_DIR), outside the course and the private folder. An
accepted reply's output is copied into its job's sessions/ folder first, and the staging folder is deleted only
after the step that used it is committed. The accepted weeks and calibration evidence live in a private folder outside the repo and every course.

## Rough math

| What | Sum | Result | Target |
| --- | --- | --- | --- |
| Agent sessions per week | Preparation: code 1, writing 3, Coach 1, review 1, then about 4 rounds of repair 1 and closure 1. Tailoring: up to 3 small Coach and 3 Reviewer sessions; none in round 1 | About 14 in round 1 | None directly; feeds usage |
| Model turns per session | A session that uses tools (building code, running tests) rereads its context each turn: the build session about 20 turns; writing, coaching and reviewing about 3 each | About 50 turns a week | None directly; feeds usage |
| Model input per week | About 50 turns times 30,000 to 60,000 tokens of context (plan 10,000 to 20,000, templates and tone 5,000, the previous week's code summary 10,000 to 20,000, the document under review up to 30,000), most of it reread from the cache | About 1.5 to 3 million tokens | The repo engine read 120 to 380 million per week: about 50 to 100 times less |
| Model output per week | 6,000 to 7,000 lines of documents at about 12 tokens a line, plus code, plus fixes | About 0.1 to 0.15 million tokens | The repo engine wrote 0.4 to 0.8 million |
| Share of a $20 window | Can't be worked out: plans don't publish their window size in tokens | Unknown: an accepted gap (owner, 2026-11-16) | At most 50%. Test T2 is a hard gate after stage 5: real meter readings across every attempt; if a week can't fit, we reshape before the build loop |
| Disk per week | Documents about 0.5 MB; code and recorded runs a few MB, capped per run | About 5 to 10 MB | None set |
| Disk per course | 57 weeks times 10 MB, plus lab models shared once (a few GB) | About 0.6 GB plus models | None set |
| Checks over the 30 accepted weeks | About 200,000 lines, read once by compiled code | Seconds | Fast enough to run on every change |
| Running cost per month | Everything runs locally | $0 beyond the learner's AI plan | $20 plan only (brief) |

The input estimate is the main reason this design can meet the usage driver: each agent turn sees tens of thousands
of tokens, not half a million. It is still an estimate; only T2 can prove the driver.

## Failures

| Part | How it fails | What users see | What the system does |
| --- | --- | --- | --- |
| AI plan | The window stops at its plan's usage limit during preparation | "Preparing; waiting for your AI tool" | The job stays open and is reissued after its time limit; after the reset the learner says "continue" and the skill takes it again; nothing was promised yet |
| AI plan | Usage limit reached during tailoring | Nothing | Tailoring ends; the newest certified version is delivered |
| Admission | The certificate doesn't match, the previous package was remade, the rules changed, a lab image is missing, or the disk is full | "W03 is still being prepared" | Preparation redoes what changed, then admission runs again; nothing was promised yet |
| Helper | Hangs, runs too long, or the window closes mid-job | "Waiting for your AI tool" while no window takes jobs | The job's time limit passes and the job is reissued fresh; a late reply to the old job is refused |
| Helper | Reply has the wrong shape | Nothing | submit_job refuses it with the shape error and the skill retries once; then the job is reissued fresh once |
| AI model service | Outage or network error | The window shows the tool's own error | The job waits and is reissued after its time limit; the engine itself calls no service |
| AI tool | Logged out, not installed, or no window open | "Waiting for your AI tool" | Jobs wait; only the learner can open a window or sign in |
| Agent's code | Fails its tests | Nothing | Goes back to Package Maker as an issue, with the failing output |
| Lesson code run | Hangs or uses too much memory | Nothing | Stopped by its time and memory limits; reported as an issue |
| Recorded run | Missing or corrupt | Nothing | Records it again once; then reruns the step that made the code |
| A check | Crashes, or its report is missing | Nothing | Counts as failed; reruns once. In preparation, a second crash is an engine fault that pauses preparation, flagged for us. In tailoring, it drops that change |
| Reading page writer | Fails, or the assembled page misses a visualization | Nothing | In preparation, a missing visualization is a condition and a writer crash is an engine fault, flagged for us. In tailoring, the change is dropped and the certified page stays |
| After commit | Any row in this table | Nothing | Nothing pauses after commit: the failing change is dropped or tailoring ends, and the certified version is delivered. Delivery needs only the package folder and its reserved space, not the AI tool or the lab |
| Lab service (Postgres, a local model) | Down or won't start | Nothing at first | Restarts its container once from the lab setup; if it still fails, pauses with "Lab service X won't start" |
| Container tool | Not installed or not running | "Please install or start Docker or Podman" | Pauses before any run; one of the few things only the learner can fix |
| Repair rounds | A condition stays open | Nothing | It goes back to the next repair with the reviewer's reason; after 3 tries, or after round 12, its part is rewritten from scratch in the next order (at most 3 orders); never reported to anyone |
| Tailoring | A Coach change fails a check or the Reviewer, three times, or the deadline passes | Nothing | Each failed change is dropped; the newest certified version is delivered |
| Computer | Restarts mid-week | The package resumes when forge starts again | Reruns the interrupted step from its last commit mark; half-written files are discarded. After commit, the deadline is unchanged and delivery needs no model |
| Disk | Full | "Free some disk space" | Pauses before writing |
| Course data | A plan or template is malformed | "Course data error in FILE: REASON" at import | Rejects the import; nothing runs on bad course data |

| Rule | Value or reason it does not apply |
| --- | --- |
| Time limit for each call | Each agent job: 30 minutes, then it is reissued; each lesson code run: 2 minutes; each test suite: 10 minutes (set in the course's lab setup, since lessons differ) |
| Retries, with growing waits and a random delay | Agent jobs: reissued fresh after each timeout, because waiting for a window is not a failure, and once after a second wrong shape; the window's tool handles its own outages and plan limits |
| Reject new work when busy | One package job per course at a time; a second request waits behind it and says so |
| Keep working with the last good data | Delivered versions never change; a resumed job reruns only its interrupted step |

How the engine treats the AI plan, the outside system every driver depends on:

```mermaid
stateDiagram-v2
    state "Waiting for a window" as Waiting
    state "Reissued" as Rerun
    [*] --> Waiting
    Waiting --> Working : the forge skill takes the job
    Working --> Rerun : no reply in time, or a wrong shape twice
    Rerun --> Waiting : the job is open again, fresh
    Working --> [*] : the reply is handed in and checked
```

**The pitch's risky parts:**

| Risky part | How the design handles it |
| --- | --- |
| Where the plans come from | A hand-run tool imports the repo's 57 compiled plans into the course's Design Warehouse once; the engine reads only that |
| 15 visualization types | One recorder per lesson language feeds one data format; the TypeScript script draws each type from it; checks compare every shown value with the recorded run |
| Labs | The course's lab setup names its container images, services and limits; the runner starts what it names in Docker or Podman |
| Accepted weeks were bigger than the line target | The line check rules, as a ceiling (owner, 2026-11-17): a document holds at most its target and is never padded to reach it; Package Maker's brief states each document's line ceiling and the word limits. The no-false-alarm test covers only rules the accepted weeks followed (owner, 2026-11-16): each rule records which accepted weeks must pass it. The line target is new, so it is tested on hand-marked texts instead, never weakened to pass old weeks |
| Agents on two tools | One small adapter per tool in crates/agents; the brief and reply shape are the same for both |
| Fixes converge | The repo engine's method: frozen numbered conditions, closure by the same reviewer on the repair's diff only, closed conditions never rechecked; a part still open after 3 tries is rewritten fresh in a new order, at most 3 orders |
| Delivery must never fail | Preparation one package ahead, a certificate, admission in code, then commit; after commit no step needs a model, and the certified version is always there to deliver (Fable, Astra) |
| Build size limits (30 sessions; visualizations at most 6) | Counted in the status file at the end of every build session; the builder stops and reshapes with the owner when a limit is reached |

## Security

- **What are we building?** A local program that hands agent jobs to fresh helpers inside the learner's open AI
  tool window, and runs the code those helpers write. It never starts an AI session itself.
- **What can go wrong?** The main danger is code written by an agent doing harm when it runs, and helpers touching
  files outside their package.
- **What will we do about it?**
  - Lesson code runs only inside a lab container: no internet, only the lab services its course names on a private
    container network, write access only to its run folder, and time and memory limits.
  - Each job names its own staging folder in the desk folder, outside the course. The forge skill starts the job's
    helper there and tells it to write nothing else; the forge window runs in the desk folder, so its sandbox or
    permission mode blocks writes to the course, and both window tests try such a write and must see it fail. The
    engine checks only that folder's output and copies it in; state, check reports, recordings, findings and
    delivered versions are written only by the engine.
  - The Reviewer gets a read-only snapshot of the documents and code, without the writers' briefs and replies.
  - Every agent input is listed in a manifest and scanned for the target week's accepted text before the job is
    handed out. The accepted weeks and calibration evidence live outside every course and are never copied in.
  - The reading page escapes all package text, turns Markdown's raw HTML off, embeds run data as escaped JSON, and
    carries a content security policy (default-src 'none', plus only the shipped script and its styles). It loads
    nothing from the internet.
- **How will we know it worked?** Tests must fail when they try to: write outside the run folder or reach the internet
  from lesson code; write outside the staging folder from a helper in a Codex or a Claude Code window; run a script planted in
  package text, or load an outside resource, from the reading page.

```mermaid
flowchart LR
    subgraph trusted[Trusted: the learner's computer]
        forge[forge] --> folder[(Course folder)]
    end
    subgraph partly[Partly trusted]
        sessions[Helpers in the learner's window]
        model[AI model service]
    end
    subgraph untrusted[Not trusted]
        code[Lesson code written by agents]
    end
    forge -->|jobs over MCP: brief, staging folder only| sessions
    sessions -->|HTTPS| model
    forge -->|container, no internet| code
    folder -->|local file| browser([Browser])
```

| Threat | Question to ask | Answer |
| --- | --- | --- |
| Spoofing | Can something pretend to be the engine or the learner? | The MCP server talks only over standard input and output to the AI tool that started it; it opens no network port |
| Tampering | Can an agent or lesson code change files it shouldn't? | The engine copies in only a job's staging output, and it alone writes evidence; lesson code writes only to its run folder; delivered versions are never rewritten; clean is tied to file hashes |
| Repudiation | Can a change go unrecorded? | Every step, job, check result and fix is logged in the package's folder |
| Information disclosure | Can private data leak? | Agents get only the inputs in their manifest, scanned for accepted text (N6); lesson code has no internet; the reading page loads nothing from outside and runs only the shipped script |
| Denial of service | Can a hung helper or run stop the engine? | Every agent job has a time limit and is reissued; every run has time and memory limits; one package job per course |
| Elevation of privilege | Can lesson code gain more access? | Containers run without extra rights, as a normal user (rootless Podman on the owner's machine); forge never runs as root |

## Privacy

| Personal data | Where it lives | Who can see it | How long it stays | How the system deletes it |
| --- | --- | --- | --- | --- |
| Learner profile: hours, study days, settings, computer details | course.json in the course folder | The learner; the Coach's brief gets a short summary | Until the learner deletes the course | Deleting the course folder removes it |
| The owner's AI Engineering course and accepted weeks | The owner's computer, outside the repository | The owner | Until the owner decides at launch | Never committed to the repository |
| Prompts and replies sent through the AI tool | The AI provider, under the learner's plan | The provider, under its own terms | The provider's rules | Outside our control; briefs carry only what the step needs |

## Monitoring

| Part | Speed | Traffic | Errors | How full | Alert |
| --- | --- | --- | --- | --- | --- |
| Loop | Time per step and per package | Packages per day | Failed steps, orders and rounds used, findings per review, tailoring changes dropped | Steps waiting | The status tool shows "preparing", "paused until HH:MM", "ready", "tailoring" or "delivered" |
| Job desk | Time per job | Jobs per package | Wrong-shape replies, reissued jobs | Usage per job and per week, read from the tool's local logs | A week over its usage target is flagged in its usage log |
| Code runner | Time per run | Runs per package | Failed or killed runs | Disk used by recorded runs | A lab service that won't start pauses the job with its name |
| Course folder | Not needed | Not needed | Write errors | Free disk | Pauses before writing when the disk is nearly full |

## Decisions

| Choice | Door | Note |
| --- | --- | --- |
| One Rust program, not services | One-way | Written |
| Agents are fresh helpers inside the learner's open AI tool window; never headless | One-way | Written |
| The engine drives the loop as fixed code | One-way | Written |
| Everything course-specific is course data | One-way | Written |
| Visualizations come only from recorded runs | One-way | Written |
| Plain files, no database | Two-way while the data is small | Not needed |
| Labs in containers (Docker or Podman), not bubblewrap | Two-way: the runner is one module | Not needed (owner's choice, agreed.txt A18) |
| A small MCP server of forge's own, not the official kit | Two-way; the MCP layer is thin | Not needed |
| The repo engine's method, in small fresh sessions | One-way: the loop, the Reviewer's replies and the package data rest on it | Written |
| Prepare one package ahead; the promise starts at commit | One-way: the phases, the certificate and the status the learner sees rest on it | Written |
| Agents work only in staging folders; the engine owns all evidence | One-way | Written |
| Keep every delivered version; keep only the latest draft | One-way: a deleted draft can't be recovered | Written |

> **One Rust program, not services.** The engine, internal API, MCP server and checks are one program, so a
> learner installs one thing and the core is never duplicated. Splitting later is possible along the module
> lines; merging services back would be a rewrite.

> **Agents are fresh helpers inside the learner's open window; never headless (owner, 2026-11-16).** The owner banned
> headless sessions for the engine and the build. The engine never holds an API key and never starts an AI session.
> The forge skill, in the learner's open Claude Code or Codex window, takes each agent job over MCP and runs it in a
> fresh helper (a subagent), so each agent still gets a small fresh context on the learner's plan, and the Reviewer
> still never sees the writers' work. The engine owns the order, the checks and every piece of evidence, as before.
> The cost: model steps move only while a window is open; after a plan limit the learner says "continue" once the
> plan resets; usage is read from the tools' local logs. The losing option, sessions the engine starts headless, is
> banned. It replaces design-2's decision "Agents are headless sessions of the learner's own AI tool".

> **The engine drives the loop as fixed code.** No AI decides the order of steps, so no step is skipped or
> repeated, and pause and resume work from saved state.

> **Everything course-specific is course data.** Plans, templates, tone rules, the visualization map and the lab
> setup live in the course folder, so the engine never names a course and goal 9 holds.

> **Visualizations come only from recorded runs.** A stepped visualization replays a recorded run of real code,
> and checks compare every shown value with it. A cited source alone supports only a still. Nothing is drawn by
> guess.

> **The repo engine's method, in small fresh sessions (owner, 2026-11-16).** The repo engine delivered 30 of 30
> weeks clean, because its finding lists stayed small and its closure looked only at each repair's diff, so every
> round was smaller than the last. forge copies that method step for step. Only the huge session that rereads
> everything at every step is replaced, by small fresh sessions and checks in code, which is where the usage saving
> comes from. The losing options were a hard three-attempt cap, which can't promise delivery, and study_master's
> design, whose 138-item model checklist per week and 39 checks produced lists too long to converge.

> **Prepare one package ahead; the promise starts at commit (owner, 2026-11-16).** Fable and Astra each found that
> a capped write-and-check loop always keeps some chance that all its tries fail, and that the only way to promise
> delivery is to hold a clean result before promising. So the repo engine's method runs ahead, as preparation, and
> admission in code decides when the promise can start. After commit, the certified version is always there to
> deliver, so no model, plan limit or failed tailoring can stop it. The cost: the first package of a course waits
> for its preparation, and a tailoring change that fails arrives one package late. The losing option was Astra's
> bounded design without a stock, which ends "withheld" when three attempts fail (Fable put that at one course in
> four).

> **Agents work only in staging folders; the engine owns all evidence.** An agent can't change state, check reports,
> recordings, findings or delivered versions, so "clean" can't be faked. The cost is one copy step after each
> session.

> **Keep every delivered version; keep only the latest draft.** A remade week becomes v2 beside v1, and "current"
> points to the newest, so the learner never loses what they studied (A17). Older drafts are deleted when a newer
> one is committed, which keeps disk use small; the sessions folder keeps each draft's briefs and replies.

## Review findings

| Check | Where to look | Result |
| --- | --- | --- |
| Every must-have has a home in the structure | Steps 1 and 4 | Pass, now including "Run my code" |
| Every design driver has a number that the rough math meets | Steps 2 and 7 | Pass, with one accepted gap: the window share is unknown until T2, a hard gate after stage 5 (owner, 2026-11-16) |
| Every part has an answer for slow, down, and bad data | Step 8 | Pass after fixes: provider outage, crashed checks, bad recordings and reading-page errors added |
| Every kind of file has a home in the folder map | Step 6 | Pass after fixes: sessions, learner runs, versions, prior work and the private calibration folder placed |
| Every one-way door has a decision note | Step 10 | Pass after fixes: staging folders and version keeping added |

Reviewer: GPT-6.1 Sol at xhigh, in a fresh session, on 2026-11-16.

| Finding | Fixed or why it stays |
| --- | --- |
| 1. The usage claim is unsupported | Stays as an accepted gap (owner): tool turns added to the math; T2 is a hard gate after stage 5, with real meter readings across every attempt |
| 2. Agents can write inside the delivery boundary | Fixed: staging folders, engine-owned evidence, a read-only Reviewer snapshot, and tests for both tools' write limits |
| 3. The reading page is an open security boundary | Fixed: escaping, raw HTML off, escaped run data, a strict content security policy, nothing loaded from outside |
| 4. "Clean" isn't tied to the final version | Fixed: checks and verdicts tied to file hashes, a dependency map, and the assembled page checked |
| 5. Code checks skip the A/B rule | Fixed: every code check must beat Sol on hand-marked texts first; judgement starts with the Reviewer |
| 6. Saved files don't make resume safe | Fixed: atomic commits, repeatable steps, one lock per course, and resume into the interrupted step |
| 7. The accepted text isn't fully kept out | Fixed: input manifests, a scan before every session, and a private folder outside every course |
| 8. Proof weeks lack the earlier weeks' work | Fixed: earlier weeks' real work imported per proof week, never the target week's accepted text |
| 9. Calibration fights the new line target | Fixed (owner): the no-false-alarm test covers only rules the accepted weeks followed; new rules use hand-marked texts |
| 10. No path for the learner's own runs | Fixed (owner): "Run my code" plus a checked visualization manifest per Practical part |
| 11. Unlimited fixes can pass the stop rule | Superseded (owner, 2026-11-16): forge follows the repo engine's method; usage is measured by T2 |
| 12. Some failures have no safe outcome | Fixed: bounded retries, visible paused states, and any missing or failed check blocks delivery |
| 13. Remakes have no version model | Fixed: v1, v2 and a "current" mark; only the latest draft kept; decision note added |
| 14. Runtime files have no home | Fixed: sessions, learner runs, versions, prior work and calibration placed in the folder map |

## Open questions

| Question | Who can answer | Answer or owner's choice |
| --- | --- | --- |
| How the engine reads a plan's usage share from Codex and Claude Code | Test T2, after stage 5 | Carried to planning |
| Luna's effort level for each agent | Owner, after T1 and T2 | Carried to low-level design |
| How many writing sessions a week needs | Low-level design | Carried |
| Whether each tool's helpers can be continued for a closure, take a model and effort, and log their usage locally | The build's large tests (M4) | Carried; a closure falls back to a fresh Reviewer given its frozen findings and the diff |
| N14 (resume after a plan limit) now needs the learner to say "continue" once the plan resets, because a window can't wake itself | Owner | Carried: a cost of the change to helpers, reported to the owner at the end of stage 6. N14 is traced to that reading: after the reset and one "continue", the package finishes with no finished step lost |
| Testing the lab containers on Windows and Mac | A later round | Out of scope in round 1 |

## Approval

The owner approved this design on 2026-11-16 (design-1), and approved the rebased design on 2026-11-16 (design-2).
Reopened from stage 6 when the owner banned headless sessions; agents became helpers in the learner's open window
(owner's choice, 2026-11-16); the doc change approved under the owner's delegation on 2026-11-16 (design-3).
Reopened from stage 6 when Sol's M1 review found the MCP server hand-written; the design keeps forge's own small
MCP server, approved under the owner's delegation on 2026-11-16 (design-4).
The owner made the line target a ceiling, never a floor, on 2026-11-17, after W03 passed the token stop rule padding its lessons to reach the floor (design-5).

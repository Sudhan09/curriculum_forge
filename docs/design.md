# High-level design for curriculum_forge

Owner: Hari
Date: 2026-11-26
Discovery brief: [brief.md](brief.md) (brief-4)
Pitch: [pitch.md](pitch.md) (pitch-6)
Status: Approved

## What this design builds on

| What | Where it comes from | Used in |
| --- | --- | --- |
| Must-haves, size limit (40 sessions), stop rules | Pitch | Structure, folders, decisions |
| Needs N1 to N14, quality needs, success measures | Brief | Drivers, rough math |
| Risky parts and T1 to T3 | Pitch, brief | Failures |
| The weekly engine | ai_eng_canonical, `src/weekly_engine/`, its `weekly_generator` skill, read at commit 1413aa3e | Package Maker |
| The video pipeline | concept_shorts, `src/concept_shorts/`, its `create_video` skill, read at commit 554c8a4 | Video Maker |
| The agreed rules for the Scout and Designer | `skill_template.md`, the five `curriculum_template_*.md` files | Scout, Designer |

## Design drivers

| Quality need | Number | How much it matters | How hard it is | Design driver |
| --- | --- | --- | --- | --- |
| Clean output (N4, N5, N8) | 0 open conditions in an accepted package; 0 failed checks in a passed video | Highest | Solved twice already | Keep both flows exactly; change only what reads a course |
| Fidelity to the originals (N13, N14) | Every copied test passes, except tests of AI Engineering data, which move to fixtures | High | Medium | Copy whole programs with their tests; edit at the course seams only |
| Global (N10) | 0 course names in code; a second tiny course runs with 0 code change | High | Medium | Every course fact lives in the course folder, read through one unit plan |
| Real front-end code (N6) | The same page under the same clock gives frames at least 70 dB alike, the video pipeline's own bar | High | New | A hidden browser on a virtual clock; T1 proves it first |
| Side by side (N11) | Package N's videos start once N is reviewed, while N+1 is written | Medium | Low | The Video Maker starts from the Package Maker's record, never from a message |

## Context map

```mermaid
flowchart LR
    owner([Owner, the learner]) -->|quiz answers, two approvals, video stops| forge[curriculum_forge in T3 Code threads]
    web[Web pages] -->|sources the Scout reads| forge
    forge -->|prompts| models[Model providers: Claude, Gemini Neon]
    forge -->|script lines| vertex[Google Vertex AI: Aoede voice]
    forge -->|stage code, scenes| colab[Colab L4 machines]
    forge -->|video files| drive[(Samsung T7 drive)]
    originals[ai_eng_canonical, concept_shorts] -->|copied once, read only| forge
```

| Outside system | What moves | Direction | Who runs it |
| --- | --- | --- | --- |
| Claude (Opus 5.5, Fable 5.2) and Antigravity (Gemini 4 Neon) | Agent work in visible threads | Out and back | Anthropic, Google |
| Google Vertex AI | One script line per request; audio back | Out and back | Google; the owner's key, outside Git |
| Google Colab | Stage code, fonts, scenes and page facts; drawn pieces back, checked by sha256 | Out and back | Google; the owner's switch and sign-in |
| Web pages | What the Scout reads and cites | In | Anyone; treated as data |
| The T7 drive | Finished video files | Out | The owner |
| The originals | Code, tests, skills and docs, copied once at the named commits | In | The owner's other projects; never written by forge |

## Chosen structure

Two copied programs side by side, a small forge core between them, and the Scout and Designer in front. Each course
is its own Git repository, because the engine commits and accepts packages by commit.

```mermaid
flowchart LR
    scout[Scout agent] -->|skill files| course[(Course repo)]
    designer[Designer agent] -->|curriculum| course
    core[forge core] -->|checks, unit plans, phase record| course
    pm[Package Maker: orchestrator + package_generator] -->|packages, engine record| course
    vm[Video Maker: boss + 4 agents] -->|video folders, status| course
    vm -->|video files| drive[(T7 drive)]
    pm -. package_reviewed .-> vm
```

| Part | What it does | Tools | Where its data lives |
| --- | --- | --- | --- |
| Scout | Asks about the learner's background and quizzes them by the agreed rules, then reports levels, shows depths and hours, and writes one skill file per skill | An agent (Opus 5.5 xhigh) with its own skill page; web search and fetch | `learner/` and `skills/` in the course repo |
| Designer | Picks the template for the chosen package length and writes the curriculum from the skill files, marking each unit theory only, or theory and practicals | An agent (Opus 5.5 xhigh) with its own skill page; the five templates | `curriculum.md` in the course repo |
| forge core | Holds the course layout and checks the skill files and the Quality Seal. Turns the curriculum into `course.yaml` and one unit plan per unit, keeps the phase record, says what each phase may start, replays from the records after a stop, and writes the proof report | Python, plain code, no model | `forge.json` and `plans/` in the course repo |
| Package Maker | The weekly engine, copied: plan, write, examine, merge, one repair, close, accept, then the orchestrator's review. Gates G1 to G9 and G11, plus the new front-end frame gate. One package_generator thread writes every package of the course | Python (the copied engine), its runner, a hidden Chrome for pages | `packages/`, `state/`, `concepts/`, `references/` in the course repo |
| Video Maker | The video pipeline, copied: the unit's plan (scores and practical map), script, voice, pictures, scenes, render, checks, judging. Four agent threads | Python and the stage (HTML, JS, Three.js), faster-whisper, ffmpeg, Chrome, Vertex AI, Colab | `videos/` in the course repo; video files on the T7 drive |

How data moves: the Scout and Designer write plain files. forge core checks them, records the owner's two approvals,
and writes the unit plans. The Package Maker plans each unit from its unit plan, so it takes the place of the
engine's AI Engineering reader. It writes the package, accepts it and records `package_reviewed`. The Video Maker
reads that record, then reads the accepted package through one reader for every course, and makes the unit's videos.
Nothing passes between programs except files and records in the course repo.

### Main sequence

```mermaid
sequenceDiagram
    participant O as Owner
    participant S as Scout
    participant D as Designer
    participant C as forge core
    participant P as Package Maker
    participant V as Video Maker
    O->>S: "I want to learn front-end motion design"
    S->>O: background questions, then the quiz, one question at a time
    S->>O: levels, depths with hours; owner picks depth, hours and package length
    S->>C: skill files
    C->>C: skill-file checks pass
    O->>C: approve the skill map
    C->>D: start
    D->>C: curriculum
    C->>C: Quality Seal passes; unit plans written
    O->>C: approve the curriculum
    loop each unit, in order
        C->>P: unit N may start
        P->>P: plan, write, examine, merge, repair, close, accept, review
        P-->>V: package_reviewed for unit N (record)
        par
            V->>V: unit N's videos: plan, scripts, voice, pictures, scenes, render, judge
        and
            P->>P: unit N+1
        end
    end
    V->>O: the three stops only: voice, first video of each kind per course, a lane failed twice
```

### Data

| Data | Lives in | Owner part | Copies | Which copy wins |
| --- | --- | --- | --- | --- |
| Learner profile and quiz report | `learner/` | Scout | None | The file |
| Skill files | `skills/` | Scout | None | The file |
| Curriculum | `curriculum.md` | Designer | None | The file |
| Unit plans | `plans/<unit>.json` | forge core | Read by both programs | The file, rewritten only from the curriculum |
| Phase record | `forge.json` | forge core | None | The file, written only by forge commands |
| Engine record, briefs, conditions, acceptances | `state/` | Package Maker | Git history | The create-once acceptance |
| Earlier acceptance revisions | `state/<unit>/accepted_<n>/` | Package Maker | None | The newest revision with `package_reviewed` (D6) |
| Course settings: units, bands, tools, names | `course.yaml` | forge core | Read by both programs | The file, rewritten only from the curriculum |
| Proof report | `proof.md` | forge core | None | The file, rewritten from the records on each run |
| Concept maps | `concepts/<unit>.yaml` | Package Maker | None | The map the orchestrator approved |
| Packages | `packages/<unit>/` | Package Maker | Git history | The accepted commit |
| Reference builds and recorded runs | `references/<unit>/`, `packages/<unit>/evidence/runs/` | Package Maker | None | The accepted commit |
| Video folders: script, scenes, pictures, status | `videos/<unit>/...` | Video Maker | Git history | `status.json` |
| Video files | T7 drive, `forge/<course>/<unit>/...` | Video Maker | None | The file named in `status.json` |
| Voice clips | `videos/.../voice/`, Git-ignored | Video Maker | Google's raw audio kept beside each clip | The clip made at the current settings |

### Course seams

Every place the originals read one course, and what forge reads instead. Nothing else in the two programs changes.

| Original tie | Where | forge replacement |
| --- | --- | --- |
| The week calendar and settings: bands, tools, flags, chunk names | engine `data/weeks.yaml`, read by `run.py` | `course.yaml` in the course repo, one entry per unit, written by forge core from the curriculum and Pace & Fit |
| The week plan from AI Engineering XML chunks, the topic index, the interview roadmap and the contract register | engine `weekplan.py`, `topic_index.py`; the brief's source digests in `run.py` | The unit plan (`plans/<unit>.json`), in the same shape as the engine's week plan, made from the curriculum |
| The writer's prompt files | engine `data/prompts/study_master/` | Copied into `templates/package/prompts/`, with no course words |
| The record's stages and the website switch | engine `pipeline.py` (five stages, site precheck before review), `data/switches.yaml` | Two stages kept, `package_accepted` and `package_reviewed`. The research and site stages, the site precheck and doctor's site tests are removed. `switches.yaml` keeps `check_limit` |
| The pinned code runner | engine `state/runner`, built from each week's `tools` | One runner per course in `state/runner`, Git-ignored, built from `course.yaml`; Node and the pinned Chrome are added for pages |
| Concept maps derived from old acceptances | engine `concepts.py derive` | `concepts draft`, then the orchestrator's yes (the engine's ruling 10); `derive` is unused |
| Lesson file layouts | video `lesson.py`, `data/sources.toml` | One reader for forge's package layout, which uses the engine's templates for every course |
| Units: AI Engineering weeks and LeetCode sub-patterns | video `units.py` | Units from the unit plans and concept maps |
| Topic scores from earlier AI Engineering weeks and the foundation weeks, "for this owner" | video `plan.py` | Scores from the learner's quiz levels and the course's earlier units |
| Practical steps read from `weekNN_practical.md` | video `plan.py` | The same steps, read through the one reader |
| Prompts naming "the owner, a beginner in software and AI" | video `brief.py` and the role pages | The learner's profile from `learner/` |
| The top-left tag and the `made/ai_engineering/...` folders | video `lesson.py`, `paths.py` | The course and unit names from `course.yaml`; folders under `videos/` |
| Per-subject script structures and benchmarks | video `docs/script_structures/` | One theory and one practical structure for coding courses, generalised from the AI Engineering pair, in `templates/video/` |
| Package files and titles: Theory, Practical and Answers for every normal week; "Week N" or PF/PR titles; a reference build for every Practical | engine `run.py` `files()` and the validator, G1 in `check.py` | The unit plan declares the unit's files, title and gates. A theory-only unit has a Theory alone, no reference build and no practical gates. Titles read "Unit N" |
| The course-wide teaching index and earlier Theory files | engine G7 in `check.py`, `topic_index.py` | A curriculum-wide index made by forge core from the curriculum's topic IDs, plus the course's earlier accepted units |
| Week-number branches (the W08–W14 G12 rule) | engine `pipeline.py` scheduler | Removed with G12 |
| One runner per pin set; an absolute tool path in G4; PostgreSQL 16 for SQL checks | engine `check.py` | Kept per pin set, per course. Each outside tool is named in `course.yaml` and found on this machine, never in the original's checkout |
| Course labels in the video checks and flow: `covered` knows only the old labels; `linked` passes an unknown practical; `flow` treats an unknown label as theory | video `checks/covered.py`, `checks/linked.py`, `pipeline/flow.py` | Every lesson line carries course, unit and kind fields. Checks and lanes select by the kind field, and an unknown kind fails closed |
| The watch record shared by kind across courses | video `pipeline/flow.py`, `data/seen.json` | One watch record per course (D4) |
| The video plan lists practicals without proving it holds them all; `after` is checked only for existing | video `plan.py`, `units.py` | The plan is reconciled with the accepted package: every practical part is listed. `after` is the last concept whose topic IDs the part needs. Earlier concepts of the same unit count toward a topic's familiarity |
| Approved exemplars: the writer's model package; the video benchmark scripts and scenes | engine `generator.md`; video `video_rules.md`, `tests/test_pure_black.py` | Benchmark frames and test fixtures are copied with the tests. Model packages and benchmark scripts are read from the originals at the pinned commits, never copied into forge |
| Tests of features forge drops (the site and research stages, G12) | engine `tests/test_pipeline.py` and others | Dropped and listed by name. The two-session stop counts only the tests of kept behaviour |

## Losing structure

```mermaid
flowchart LR
    one[One merged program: shared readers, shared record, one skill] --> course[(Course repo)]
```

| Check | Chosen: side by side | Losing: merged into one |
| --- | --- | --- |
| Meets the design drivers | Yes: each flow stays as it runs today | Risky: the merge touches the flows that make output clean |
| Things to run and watch | Two programs and a small core | One program |
| Cost per month | The same | The same |
| Change later | Each copy can take its original's later fixes | Harder: the originals' fixes no longer apply cleanly |
| Fits the team | Yes: the owner knows both as they are | Needs relearning |

The merged program lost on the first driver. Merging two working flows is the riskiest change to make for a tidier
codebase.

## Tools

| Part | Tools | Proven or new | Why this one |
| --- | --- | --- | --- |
| forge core | Python with uv, PyYAML | Proven in both originals | Same language and layout as both copies |
| Package Maker | The copied engine (Python), its pinned runner | Proven | It is the owner's working engine |
| Front-end frame gate | Chrome headless over the DevTools protocol, with virtual time and paused animations; Node for page builds | New | The video pipeline already drives Chrome; T1 checks determinism first |
| Video Maker | The copied pipeline: the stage, Aoede on Vertex AI, faster-whisper, ffmpeg with NVENC, Colab | Proven | It is the owner's working pipeline |
| Agents | T3 Code top-level threads; the same thread tools the two skills use | Proven | No headless sessions |

### Where each part runs

```mermaid
flowchart LR
    owner([Owner]) -->|T3 Code app| threads
    subgraph pc[The owner's PC]
        threads[Agent threads] --> core[forge core and both programs]
        core --> repo[(Course repos in ~/courses)]
        core --> chrome[Hidden Chrome]
    end
    core -->|voice lines| vertex[Vertex AI]
    core -->|drawing| colab[Colab]
    core --> t7[(T7 drive)]
```

## Folder map

```
curriculum_forge/                  the code repo
  pyproject.toml, uv.lock          one uv project holding three packages
  README.md, AGENTS.md, CLAUDE.md
  src/forge/                       forge core: course layout, checks, unit plans, phase record
  src/package_maker/               the weekly engine, copied and made global
  src/video_maker/                 the video pipeline, copied and made global
  tests/forge/, tests/package_maker/, tests/video_maker/
  skills/                          the agent pages: scout/, designer/, package_maker/, video_maker/
  templates/                       skill_template.md, curriculum/ (five lengths), package/ (theory, practical), video/ (script structures)
  docs/                            brief, pitch, design, low-level design, plan, versions/
  retired/                         the old Rust crates and engine pieces, kept for reference
~/courses/<course>/                one Git repo per course
  forge.json                       the phase record
  course.yaml                      the course's units, bands, tools and names
  proof.md                         the proof report: every expected package and video, each driver's number and evidence
  learner/  skills/  curriculum.md  plans/
  concepts/  packages/  references/  state/
  videos/                          one folder per video
<T7>/forge/<course>/               the video files
```

| Folder | What belongs here |
| --- | --- |
| `src/forge/` | Code that knows the course layout; no model calls |
| `src/package_maker/` | The engine's code; course facts only through the unit plan and the course folder |
| `src/video_maker/` | The pipeline's code; course facts only through the unit plan and the course folder |
| `skills/` | The pages each agent reads, installed into the tools' skill folders by a link; a check refuses a stale copy, as the engine's doctor does |
| `templates/` | Every template an agent fills; nothing course-specific |
| `retired/` | Code nothing imports |
| `~/courses/<course>/` | Everything about one course, under Git, never in the code repo |

## Rough math

| What | Sum | Result | Target |
| --- | --- | --- | --- |
| Package time | The engine: 43 to 110 minutes a week | About 2.5 to 5.5 hours for three weekly packages | No target in v1 |
| Videos per weekly package | Weeks 6 and 7: 17 to 23 concepts plus 6 practical videos | About 25 videos a week, about 75 for three | Every one passes |
| Video time | 110 minutes from first picture to PASS for one video, with lanes running side by side across videos | Days, not hours, for 75 videos. Videos are the long pole of the proof run | Accepted: no speed target in v1; the owner's bar is 30 minutes a video |
| Drive space | 49 videos average 562 MB | About 42 GB for 75; the drive has 273 GB free | Fits |
| Course repo size | Packages and records are text; no 2.4 GB reference set is copied | Megabytes | Fits |

Measured by the proof report, not by rough math. forge core writes `proof.md` from the records, with each number
beside its threshold and the stop rule it feeds:
- the clean rates: accepted packages with 0 open conditions, and passed videos with every point at 4 or more;
- test parity: kept copied tests passing before and after globalising;
- the second tiny course running with no code change;
- frame likeness: at least 70 dB on the unchanged sample, and the planted timing change failing;
- the overlap: package N's video times against package N+1's writing times.

Gap: the pitch gave the proof run 4 sessions. Video making will run longer in wall time, but it runs on its own in its
agent threads, so it uses waiting time, not build sessions.

## Failures

| Part | How it fails | What users see | What the system does |
| --- | --- | --- | --- |
| Scout | A source can't be read, or facts can't be found | The report says what couldn't be found | Marks the guess, never invents a number |
| Scout or Designer output | A skill file or the curriculum breaks its template | The check's message | The agent repairs it; no approval until it passes |
| Package Maker | A gate fails or a review finds an issue | Nothing until acceptance | A numbered condition, one repair round, closure on the diff |
| Package Maker | A condition is still open after 3 tries | A ruling question in the orchestrator's thread | The orchestrator rules; only the owner's kind of decision reaches the owner |
| Front-end frame gate | Frames differ from the recorded run | A failed gate | A condition; a wrong animation can't be accepted |
| Video Maker | A check fails or a sheet point is under 4 | The video is not passed | One fix round, then the video is flagged for the owner |
| Vertex AI | It fails or refuses | `⏸ OWNER` | Stops; never switches voice |
| Colab | No machine or no sign-in, with the switch on | The video stops with its reason | Never draws on the PC in its place unasked |
| T7 drive | Unplugged | `make` stops and says so | Writes no video anywhere else |
| Model provider | A thread's model can't be had | The run stops | Tells the owner; never switches model |
| An agent thread | Its context compacts | Nothing | It rereads its pages, as both skills require |
| Package Maker | The orchestrator's review sends an accepted package back | The unit is not handed to videos | The acceptance moves to `accepted_<n>/`, the repair goes through the flow, and a new acceptance is reviewed. Later units whose briefs froze the old acceptance are refrozen (D6) |
| forge core | It stops between a review and the video start | Nothing | Every step is replayed from the records. Video work keys on the reviewed revision, so a replay neither loses nor doubles it |
| T7 drive | It fills up during export | The video stops with its reason | Free space is checked before a render. The file is written beside its final name, checked frame by frame, then renamed |
| Video Maker | A video's kind is unknown, or a practical is missing from its plan | The plan or check refuses | Fails closed; the unit's plan is rebuilt from the accepted package |

| Rule | Value or reason it does not apply |
| --- | --- |
| Time limit for each call | The copied limits: the video flow gives up a held job past its time limit; the engine's runner limits stay |
| Retries, with growing waits and a random delay | Vertex AI: up to three fresh takes per line, as copied |
| Reject new work when busy | One render at a time; one package at a time per course |
| Keep working with the last good data | Accepted packages and passed videos never change; a stopped run picks up from its record |

Risky parts from the pitch: T1 proves the virtual clock before the frame gate is built. T2 copies the engine and
removes one tie. T3 reads a package through the video reader with no course name in code. Each has a stop rule.

## Security

- **What we build:** a local tool that runs agents, plain code and three outside services.
- **What can go wrong:** a web page steers the Scout; a key leaks; a bad tool is installed; an agent writes outside
  its paths.
- **What we do:** web text is data. Every claim is cited, and the owner approves the map. Keys stay outside Git. No
  tool is installed less than 14 days after release, and OSV and malware checks come first. Each agent commits only its
  own paths, by path, as the engine's rules require.
- **How we know:** the leak and path checks the engine already has; Git history per course.

| Threat | Question to ask | Answer |
| --- | --- | --- |
| Spoofing | Can someone pretend to be someone else? | Single user on one PC; agents are named threads |
| Tampering | Can someone change data they should not change? | Accepted packages are create-once with a sha256 manifest; stages go stale when their files change |
| Repudiation | Can someone deny an action they took? | Every stage, ruling and hand-off is a record entry with its commit |
| Information disclosure | Can someone read data they should not see? | Course files stay local; Colab gets only drawing inputs, as the video rules list |
| Denial of service | Can someone stop the system from working? | A provider outage stops the run; the record resumes it |
| Elevation of privilege | Can someone get more access than they should have? | No sudo; agents work only in the course repo and forge's paths |

## Privacy

| Personal data | Where it lives | Who can see it | How long it stays | How the system deletes it |
| --- | --- | --- | --- | --- |
| The learner's background, quiz answers and levels | `learner/` in the course repo | The owner | Until the course is deleted | Deleting the course repo |
| The learner's study hours and choices | `learner/`, `forge.json` | The owner | As above | As above |

## Monitoring

| Part | Speed | Traffic | Errors | How full | Alert |
| --- | --- | --- | --- | --- | --- |
| forge core | `forge status`: each phase's state | Units started and done | Failed checks | Units left | A phase waiting on the owner |
| Package Maker | `pipeline status`, `stuck` | Units accepted | Open conditions | Units left | A ruling question |
| Video Maker | `flow`, `clock` | Videos made | `flags` | Lanes waiting | The three stops |

## Decisions

| Choice | Door | Note |
| --- | --- | --- |
| Copy the two systems side by side, at named commits | One-way | D1 |
| Each course is its own Git repo in `~/courses/` | One-way | D2 |
| The unit plan replaces the engine's AI Engineering reader | Two-way | D3 |
| Leave out G12, the finder, the website and pictures | Two-way | The owner's rulings 84 and 85; raw packages |
| Capstone packages (the engine's capstone kind) wait for a later version | Two-way | Not reached by the first three units |
| The first-video stop is once per kind per course | Two-way | D4 |
| The front-end frame gate uses a virtual clock | Two-way | D5 |
| Accepted packages get revisions; videos follow the reviewed revision | Two-way | D6 |

**D1 Copy side by side.** forge copies the weekly engine (1413aa3e) and the video pipeline (554c8a4) with their tests
and skills, and edits only the course seams. Merging was rejected because it changes the flows that make output clean.
Consequence: later fixes in the originals are pulled in on the owner's word, by diff.

**D2 One repo per course.** The engine accepts a package by commit and refuses to accept when its validator ran on
another HEAD, so each course needs its own tree. Keeping courses in the code repo was rejected: it mixes learner data
with code, and many courses would fight over one HEAD.

**D3 One unit plan.** The engine's week plan reads AI Engineering XML, a topic index and an interview roadmap. forge
writes one unit plan per unit from the curriculum instead, and both programs read it.

**D4 First video per kind, per course.** A new course has a new look in its pictures. The owner watches the first
theory video and the first practical video of each course before the rest go on. Once per kind across all courses was
rejected, because a new subject could slip through unseen.

**D5 Virtual clock.** Pages are opened with their animations paused and stepped by the DevTools clock, so the same
page gives the same frames. The expected stills and strips come from the sealed reference build, captured once when the
reference is sealed and frozen in the candidate's manifest before examine. The gate then renders the package's own
code and compares. The review looks at every still against the lesson's words, so a page that is consistently wrong
fails there. T1 must show at least 70 dB on an unchanged sample, and must fail a planted timing change, before the gate
is built.

**D6 Acceptance revisions.** The engine's acceptance stays create-once. When a review sends a package back, the old
record moves to `accepted_<n>/`, as the engine's ruling 2 already does for rebuilt weeks, and the unit is accepted
again. The video hand-off names the reviewed revision's commit and hashes, so videos never start on a revision that is
going back. A later unit whose brief froze the old acceptance is refrozen before it goes on.

## Review findings

| Check | Where to look | Result |
| --- | --- | --- |
| Every must-have has a home in the structure | Pitch must-haves, Chosen structure | Fail in Astra's review; Pass after fixes 1 and 8 |
| Every design driver has a number that the rough math meets | Drivers, Rough math | Fail in Astra's review; Pass after fix 8 (the proof report measures each); the video wall time is a stated gap |
| Every part has an answer for slow, down, and bad data | Failures | Fail in Astra's review; Pass after fixes 3 and 9 |
| Every kind of file has a home in the folder map | Folder map | Fail in Astra's review; Pass after fix 7 |
| Every one-way door has a decision note | Decisions | Pass (D1, D2) |

The owner moved the review from Sol to GPT-6.2 Astra at xhigh. Sol's one note before it stopped was that the
originals tie acceptance and video planning to more than a curriculum reader. Claude checked those ties itself and
added the Course seams table. Astra's findings follow.

| Finding | Fixed or why it stays |
| --- | --- |
| Acceptance and review depend on more than the week plan: weeks.yaml, the prompt files, the site precheck, the switches and the runner | Fixed: the Course seams table names each tie and its replacement |
| Video planning reads earlier AI Engineering weeks, the foundation weeks and AI Engineering file layouts | Fixed: same table |
| Astra 1: a theory-only unit can't pass the copied engine | Fixed: the unit plan declares files, title and gates (Course seams). The low-level design tests a one-day theory-only unit to reviewed acceptance |
| Astra 2: a new course can slip past the video checks and the watch stop | Fixed: kind fields, fail closed, one watch record per course (Course seams, D4) |
| Astra 3: no recovery when a review sends an accepted package back | Fixed: D6 and a failure row |
| Astra 4: validation still reads course-wide indexes, week branches, runners and outside tools | Fixed: four Course seams rows |
| Astra 5: the frame proof could pass a consistently wrong animation | Fixed: D5 names who sets the expected frames, when they freeze, and the planted timing change |
| Astra 6: the video plan can omit a practical | Fixed: reconcile with the accepted package; `after` from topic IDs (Course seams) |
| Astra 7: missing homes for `course.yaml`, exemplars and retired tests | Fixed: folder map, Data, Course seams |
| Astra 8: no accountable part checks the proof run | Fixed: forge core writes the proof report (Rough math, Data) |
| Astra 9: forge core crashes and a full drive aren't handled | Fixed: two failure rows |

## Open questions

| Question | Who can answer | Answer or owner's choice |
| --- | --- | --- |
| None open | | |

## Approval

The owner approved this design on 2026-11-26 (design-8), after GPT-6.2 Astra's review and its nine fixes, and approved its "project" wording with the low-level design (design-9).

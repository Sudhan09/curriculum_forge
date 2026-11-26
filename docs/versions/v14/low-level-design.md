# Low-level design for curriculum_forge

Owner: Hari
Date: 2026-11-26
High-level design: [design.md](design.md) (design-9)
Status: Approved

## 1. What this design builds on

| What | Where it comes from | Used in |
| --- | --- | --- |
| Must-haves and stop rules | [pitch.md](pitch.md) (pitch-6) | 2, 6, 12 |
| Parts, tools, folder map, Course seams, D1 to D6 | [design.md](design.md) | 2, 3, 5, 10 |
| Needs N1 to N14 and the word list | [brief.md](brief.md) (brief-4) | 6, 8, 9 |
| The engine's code at 1413aa3e and the pipeline's code at 554c8a4 | ai_eng_canonical, concept_shorts | 2, 5, 6 |

Two rules shape every section:
- A copied module keeps its code, its tests and its behaviour. This document names only what changes at a seam.
- New code goes only where a must-have needs it: forge core, the unit plan, the frame gate and acceptance revisions.

## 2. Modules

One uv project holds three import packages under `src/`, as the folder map shows. Each copied package keeps its original's module split.

| Decision | Why it might change | Module that hides it |
| --- | --- | --- |
| Where a course's files sit | New kinds of course files | `forge.course` |
| The phase record's format and order | New phases or approvals | `forge.record` |
| What a valid skill file is | The skill template changes | `forge.skillcheck` |
| What a valid curriculum is | The curriculum templates change | `forge.seal` |
| How a curriculum becomes unit plans and `course.yaml` | The templates or the engine's plan shape change | `forge.unitplan` |
| Who may start what next | New phases, revisions | `forge.flow` |
| What the proof report measures | The drivers change | `forge.proof` |
| How a page's frames are rendered and compared | Chrome, the clock method, the bar | `package_maker.frames` |
| Where the engine finds the course | Course layout | `package_maker.paths` (new, replaces the engine's `REPO` constant) |
| Where the pipeline finds lessons, units and the drive | Course layout | `video_maker.paths`, `video_maker.video.lesson` |

| Module | Job | Hides | Owns this data |
| --- | --- | --- | --- |
| `forge.course` | Creates a course repo and gives every path in it; refuses a write outside it | The layout | The folder tree |
| `forge.record` | Appends phase events and answers "has this happened, at these hashes?" | The record's format | `forge.json` |
| `forge.skillcheck` | Checks skill files: the eight parts in order, the skill card, links, and no prerequisite loop | The template's rules | None |
| `forge.seal` | Checks a curriculum: its template, the Quality Seal, the Package column and day continuity | The templates' rules | None |
| `forge.unitplan` | Writes `course.yaml`, one plan per unit in the engine's week-plan shape, and the curriculum-wide topic index | The parse | `course.yaml`, `plans/`, `plans/topic_index.json` |
| `forge.flow` | Prints each phase's next work, replays after a stop, and reports units marked to refreeze | Cross-program ordering | None (reads every record) |
| `forge.proof` | Writes the proof report from the records | The measures | `proof.md` |
| `forge.cli` | The `forge` command | Argument parsing | None |
| `package_maker.run`, `check`, `pipeline`, `concepts` | The engine's flow, gates, record and maps, as copied | As in the original | `state/`, `packages/`, `concepts/`, `references/` |
| `package_maker.frames` | The front-end frame gate | The browser and the clock | Frames under `packages/<unit>/evidence/runs/` |
| `package_maker.paths` | Finds the course root and its files | The layout | None |
| `video_maker.*` | The pipeline as copied: plan, script check, voice, stage, checks, ears, flow | As in the original | `videos/`; files on the drive |

Copy scope:

| From the engine | Kept | Dropped | Why dropped |
| --- | --- | --- | --- |
| `run.py`, `check.py`, `pipeline.py`, `concepts.py`, `done.py` | Yes, with seam edits | | |
| `weekplan.py`, `topic_index.py` | | Yes | Replaced by `forge.unitplan` (D3) |
| `pasted.py` (G12) | | Yes, with its import in the gate dispatcher | Off from Week 15 (ruling 85) |
| `capstone/pg.py` | Yes, as `package_maker/pg.py` | | G5 starts PostgreSQL through it for SQL blocks |
| `capstone/verify.py` (G10) | | Yes | Capstone units wait for a later version |
| Site, research and picture code paths in `pipeline.py` and `check.py` | | Yes, with every `switch("website")` branch | Raw packages; no finder or website. Removing the switch alone would default it to on and bring the picture checks back |
| The record reader shared by `pipeline.py` and `done.py` | Moved into a lower module, `package_maker/record_io.py` | | Breaks the `pipeline → done → pipeline` import cycle |
| `data/templates/theory_template.md`, `practical_template.md` | Yes, to `templates/package/` | `pictures.md`, `capstone_*`, `curriculum_changes.md` | No pictures; no capstones; no AI Engineering register |
| `data/prompts/study_master/` | Yes, to `templates/package/prompts/` | | |
| `data/switches.yaml` | `check_limit` | `website` | No website |
| The skill `weekly_generator` | `SKILL.md`, `common.md`, `orchestrator.md`, `generator.md` | `finder.md`, `builder.md` | No finder or builder |

| From the pipeline | Kept | Dropped | Why dropped |
| --- | --- | --- | --- |
| `video/`, `checks/`, `ears/`, `pipeline/`, `paths.py`, `cli.py` | Yes, with seam edits | | |
| `study/` (the 200 shorts' tools) | | Yes | The study is done; `docs/style.md` keeps its result |
| `retired/` | | Yes | Old looks and the old board |
| `docs/video_rules.md`, `style.md`, `design_system.md`, `tools.md` | Yes, to `templates/video/` and `docs/video/` | | |
| `data/bars/aoede_sound.json`, `data/bars/words.json`, `data/faults.json` | Yes, as package data of `video_maker` | | The sound, word and picture-sheet checks read these measured bars |
| `data/pictures.json` (main pictures already used) | One record per course, `videos/pictures.json` | | Variety holds within a course |
| `docs/script_structures/` | Generalised into `coding_theory.md` and `coding_practical.md` | `leetcode_script_structure.md` | Not a forge course |
| The skill `create_video` | Every page, with its paths moved to `templates/video/` and its benchmarks read at the pinned commit through `video-maker exemplar <name>` | | |

## 3. Dependency rules

```mermaid
flowchart LR
    cli[forge.cli] --> flow[forge.flow]
    cli --> unitplan[forge.unitplan]
    cli --> skillcheck[forge.skillcheck]
    cli --> seal[forge.seal]
    cli --> proof[forge.proof]
    flow --> record[forge.record]
    proof --> record
    unitplan --> course[forge.course]
    record --> course
    skillcheck --> course
    seal --> course
    pm[package_maker] -. reads files only .-> files[(course repo)]
    vm[video_maker] -. reads files only .-> files
```

| Module | Core or edge | May use | Must not use |
| --- | --- | --- | --- |
| `forge.course` | Core, the bottom | Standard library, PyYAML | Every other module |
| `forge.record` | Core | `forge.course` | Everything else |
| `forge.skillcheck`, `forge.seal`, `forge.unitplan`, `forge.proof`, `forge.flow` | Core | `forge.course`, `forge.record` | Each other, `package_maker`, `video_maker` |
| `forge.cli` | Edge | Every `forge` module | `package_maker`, `video_maker` |
| `package_maker` | Edge program | Its own modules, with `record_io` below `pipeline` and `done`; PyYAML | `forge`, `video_maker` |
| `video_maker` | Edge program | Its own modules, its pinned packages | `forge`, `package_maker` |

The members talk only through files in the course repo (design, "How data moves"). One list of allowed edges, kept in
`tests/boundary_edges.yaml`, is the single source for this table. The boundary test parses every import in `src/` and
fails on any edge the list lacks, and on any import cycle inside `forge` or `package_maker`. Inside `video_maker`, the
copied pipeline's in-function imports join 22 modules into one cycle; it stays as copied (owner, 2026-11-26), so the
test checks only that package's edges to the other two.

There are no ports. Each outside service has exactly one adapter, copied as is: Vertex AI, Colab, Chrome and the
thread tools.

## 4. Logic style for each module

| Module | Style | Reason |
| --- | --- | --- |
| `forge.skillcheck`, `forge.seal` | Pure functions: text in, a list of faults out | Easy to test with known bad inputs, as both originals' checks are |
| `forge.unitplan` | A pure parse, then one write step | The same curriculum always gives the same plans |
| `forge.record` | Append-only log, with an admission check before each write | The engine's record works this way |
| `forge.flow`, `forge.proof` | Read every record, then compute | No state of their own |
| `package_maker`, `video_maker` | As copied | Unchanged |

## 5. Data

| Type | Fields | Rules that always hold | Owner module |
| --- | --- | --- | --- |
| Phase record `forge.json` | `course`, `writer` (the package_generator thread's id), `events[]`: `at`, `event`, `by`, `unit`, `revision`, `hashes`, `words` | Append only. An event is admitted only when the one before it is recorded and its hashes still match | `forge.record` |
| `course.yaml` | `course`: name, slug, depth, package length, study days and hours, the learner level per area. `units[]`: id (`U01`…), index, days, kind (`theory` or `theory_practical`), title, files, gates, bands, tools, outside tools, and `templates: study_master`, the flag that keeps the engine on its agreed path | `forge course new` writes the `course` block with `units: []`, so the course root is known from the start. `forge plan` writes the units from the approved curriculum. `tools` is filled per unit by package_generator under a ruling, before `run plan`, as the engine's weeks.yaml is. Unit ids never change once a unit has started | `forge.unitplan` (units), package_maker (tools, by ruling) |
| Unit plan `plans/<unit>.json` | The keys the engine's plan builder writes (`weekplan.py`, from line 298), with each field's source in section 5.1; plus `files`, `gates`, `concept_topics`, `topic_ids` | The same curriculum gives byte-equal plans | `forge.unitplan` |
| Refreeze marks `state/<unit>/refreeze.json` | The revision that caused it | Written only by `run revise`; cleared by `run plan --refreeze` | `package_maker.run` |
| Topic index `plans/topic_index.json` | For every topic ID: its unit, its day and its taught text | Each ID appears once | `forge.unitplan` |
| Learner files `learner/` | `profile.md`, `quiz.json` (each question, its choices, the answer, sure or guessing, difficulty), `levels.json` (each area: level) | Written by the Scout; the owner may change a level | Scout agent |
| Skill file `skills/skill_NN_<slug>.md` | The eight parts of `templates/skill_template.md` | Passes `forge scout check` | Scout agent |
| Curriculum `curriculum/part_NN.md` | The template of the chosen length | Passes `forge design check` | Designer agent |
| Acceptance revision `state/<unit>/accepted_<n>/` | The earlier `acceptance.json` and its run files | Never edited; `n` only grows | `package_maker.run` |
| Watch record `videos/seen.json` | For each kind: the first video and when the owner watched it | One per course | `video_maker.pipeline.flow` |
| Proof report `proof.md` | Each expected package and video, each driver's number, threshold, evidence and stop rule | Rebuilt from the records; never hand-edited | `forge.proof` |
| Settings `~/.config/forge/settings.toml` | See section 7 | Outside every repo | `forge.course` |

### 5.1 Unit plan fields

The keys the engine's brief builder and gates read, each with its source in the curriculum template. The shape
reference is the plan builder's code (`weekplan.py` from line 298), because generated plans like W05's are local files
outside the pinned tree.

| Key | Type | Source in the curriculum | Default |
| --- | --- | --- | --- |
| `id`, `calendar`, `kind` | text, number, text | The unit id and index from `course.yaml`; `kind` is `normal` | |
| `days[]` | `{day, weekday, shape, title}` | Each `### Day N (weekday) — topic` line; `shape` is `content`, `recall`, `show` or `capstone` from the day's kind | |
| `bands` | `{theory: {name, min, max}, practical: {…}}`, numbers | The engine's week bands (theory MODERATE 2,400–2,900, practical STANDARD 1,550–2,000, Theory floor 1,100), scaled by the unit's study days over five and rounded | No `practical` band for a theory-only unit |
| `tools` | pinned list | `course.yaml` unit `tools`, set by ruling before `run plan` | `[]` |
| `objective`, `chains_into` | `{text}` | The unit block's Objective and "Feeds into" lines | |
| `ship` | `[{name, tag}]` | The unit block's Show line and the Main Work name; tag `v0.N.0` by unit order | `[]` for a theory-only unit |
| `concepts[]` | `{day, status, text}` | Each day's Concept block; `status` is `taught` | |
| `concept_topics` | `{concept text: [topic IDs]}` | Each Concept block's `[Covers …]` breadcrumb | |
| `builds[]` | `{day, status, text}` | Each Core practice task | `[]` for a theory-only unit |
| `notes[]` | `{day, text}` | The "when it doesn't apply" part of each Concept block | `[]` |
| `bugs[]` | `{day, signal: {text}, cause: {text}}` | The Fix-it line, written in the template as sign, then cause, then fix | |
| `defense_questions[]` | `{day, origin, text}` | Each Wrap-up's explain-aloud question; `origin` is `curriculum` | |
| `measured[]` | `{day, statement: {text}}` | Each `**Your result:**`, written in the template as measure, comparator, number and how it is measured | |
| `reps[]` | `{day, kind, text}` | Each Warm-up's daily rep; `kind` is `rep` | |
| `weekend[]` | `{day, kind, cold_recall, …}` | The Recall & Fix day (`recall_breakfix`) and the Show Your Work day (`show`) | |
| `checkpoint` | `{criteria: [{criterion: {text}, verify: {text}}]}` | The unit's checkpoint table, without its Running row | |
| `continuity` | `{previous: {week, kind, ship, ship_line}}` | The previous unit's plan and acceptance | `{}` for unit 1, which the engine reads as the first unit |
| `interview` | mapping | None: forge has no interview layer | `{}`, which G6's `.get` reads as empty |
| `contracts`, `contracts_called`, `threads`, `ordering` | lists | None | `[]` |
| `files`, `gates` | lists | The unit's Package column: theory only gives `[theory]` and drops the practical gates and the reference build | |

Two template lines change in the build so the parse is exact: the Fix-it line becomes "{the sign} → {the cause} →
{the fix}", and `**Your result:**` becomes "{measure} {comparator} {number} — measured by {how}". The five curriculum
templates are rebuilt from the week template, as before.

A Round 1 part of every Practical carries a `Needs:` line naming the concepts it uses. A check in the copied G1 refuses
a part without it, or one naming a concept the unit's map lacks or teaches later. The video plan's `after` is the
highest concept the line names.

The course's lifecycle:

```mermaid
stateDiagram-v2
    [*] --> Scouting : forge course new
    Scouting --> MapChecked : forge scout check passes
    MapChecked --> MapApproved : forge approve map
    MapApproved --> Designing
    Designing --> Planned : forge design check passes, forge plan writes the plans
    Planned --> CurriculumApproved : forge approve curriculum
    CurriculumApproved --> Making
    Making --> Done : every asked-for unit has its videos passed
    MapChecked --> Scouting : a skill file changes
    Planned --> Designing : the curriculum changes
```

A unit's lifecycle, across both programs:

```mermaid
stateDiagram-v2
    [*] --> Waiting
    Waiting --> Writing : the unit before is accepted, or this is the first unit
    Writing --> Accepted : run accept
    Accepted --> Reviewed : pipeline review-package
    Accepted --> SentBack : the review rules a repair
    SentBack --> Writing : run revise moves the acceptance to accepted_n
    Reviewed --> VideosMaking : forge next hands the reviewed revision to the Video Maker
    VideosMaking --> VideosDone : every video of the unit has judge_done PASS
    Reviewed --> SentBack : a later finding sends it back
    VideosMaking --> SentBack : a later finding sends it back; its videos stop, and a late completion for the old revision is ignored
```

A video's lifecycle, as copied, with its holds:

```mermaid
stateDiagram-v2
    [*] --> Scripted : script_done
    Scripted --> Voiced : voice_done (on the owner's word)
    Voiced --> Planned : plan_done, plan_passed
    Planned --> Pictured : pictures_done (each lane picture_passed, or picture_fix and redrawn)
    Pictured --> Placed : scenes_done
    Placed --> Made : make
    Made --> Passed : judge_done PASS
    Made --> Fixing : judge_done FIX
    Fixing --> Made : one fix round, then make again
    Fixing --> Flagged : still failing
    Passed --> Held : first video of its kind in this course
    Held --> [*] : the owner has watched it (flow seen)
    Passed --> [*]
    Flagged --> [*]
```

Writes that can run twice:

| Write that can run twice | Why it can run twice | Key that makes it harmless |
| --- | --- | --- |
| A phase event | A replay after a stop | (event, unit, revision): a second write with the same key and hashes is a no-op |
| `forge plan` | Rerun after a curriculum edit | The curriculum's hash; byte-equal output |
| The video hand-off for a unit | `forge next` replayed | The reviewed revision's commit and package hash |
| `run accept` | A stop between writing `acceptance.json` and recording `package_accepted` | On a rerun with the acceptance present and the event missing, `accept` records the event from the acceptance's own hash instead of exiting |
| `run revise` | A stop part way through moving the acceptance or marking later units | Keyed by the old acceptance's hash and the ruling number: a rerun finishes the same archive and the same marks |
| A video render | A rerun after a fix | The copied piece keys: frame marks and stage hashes |
| `forge proof` | Any time | Rebuilt from records |

## 6. Public faces

`forge` commands, run from the course repo:

| Module | Function | Takes | Gives back | Errors | Promise |
| --- | --- | --- | --- | --- | --- |
| `forge.course` | `forge course new <slug> --name "<name>"` | A slug and a name | A new Git repo in `~/courses/<slug>` with the layout | Exists already | Never overwrites |
| `forge.skillcheck` | `forge scout check` | `skills/` and `learner/` | One line per fault; exit 1 on any | None | Checks the skill files, and the quiz and report: 10 to 20 questions with 4 choices each; difficulty moves by the agreed rules (right +20%, wrong the same, three right in a row +40%); every main area has two or more questions; each answer has sure or guessing; the report has a level per area and overall, every missed question with its answer, and the guesses. Records `map_checked` with the files' hashes on a pass |
| `forge.record` | `forge writer set <thread id>` | The package_generator thread's id | `writer` in `forge.json` | Set already | Run once by the Package Maker when it opens the thread |
| `forge.record` | `forge approve map --words "<owner's words>"` | The owner's words | `map_approved` | `NotChecked`, `Stale` | Refuses unless `map_checked` holds at the current hashes |
| `forge.seal` | `forge design check` | `curriculum/` and `skills/` | One line per fault; exit 1 on any | None | Records `seal_passed` on a pass |
| `forge.unitplan` | `forge plan` | The checked curriculum | `course.yaml`, `plans/`, the topic index | `NotChecked` | Byte-equal for the same input |
| `forge.record` | `forge approve curriculum --words "<owner's words>"` | The owner's words | `curriculum_approved` | `NotChecked`, `Stale` | Refuses unless `seal_passed` and the plans match the curriculum |
| `forge.flow` | `forge next` | Every record | One line per phase or agent: its next work, or `nothing` | None | Never starts a model; names the revision to use; reads refreeze marks, never writes them |
| `forge.flow` | `forge status` | Every record | Each unit's state | None | Read only |
| `forge.proof` | `forge proof` | Every record | `proof.md` | None | Rebuilt each time |
| `forge.cli` | `forge doctor` | The workspace | `doctor: ready`, or each problem | None | Runs all three members' tests and checks that every installed skill points at this repo |

Changed and new faces in the copied programs:

| Module | Function | Change |
| --- | --- | --- |
| `package_maker.run` | `run plan|check|examine|merge|mark|approve|close|accept <unit>` | Reads `course.yaml` and `plans/<unit>.json` in place of `weeks.yaml` and the week plan. Takes files and gates from the unit plan, and renders the prompts for the declared files only. `plan` refuses unless `forge.json` holds `curriculum_approved` at the current plans' hashes (read as a file, not imported). `accept` takes `--writer <thread id>`, refuses one that differs from `forge.json`'s `writer`, writes it into the acceptance and the event, and reconciles a missing event on rerun |
| `package_maker.run` | `run revise <unit> --ruling N` (new) | The one writer of refreeze marks. Moves the acceptance to `accepted_<n>/` and writes `refreeze.json` for each later unit whose brief froze it; refuses without a ruling; a rerun finishes the same work |
| `package_maker.run` | `run publish` | Dropped: nothing is pushed in version 1 |
| `package_maker.pipeline` | `next`, `status`, `stuck`, `review-package`, `ruling`, `rulings`, `inbox`, `pause`, `resume`, `doctor` | Two stages only. `handover-research`, `review-research`, `site-done` and `gate` are dropped |
| `package_maker.check` | G1 to G9, G11 | G1 reads the unit title; G4 and the SQL check find their tools from `course.yaml`; G5 adds the page frame check from `frames.py`; G7 reads the forge topic index |
| `package_maker.frames` | `capture(build, plan)`, `compare(code, expected)` | New. `capture` runs when a reference is sealed; `compare` runs inside G5 |
| `video_maker.video.lesson` | `source(lesson)`, `tag(lesson)` | One reader. A lesson line reads `<course>, <unit>, Concept <n>` or `<course>, <unit>, Practical, Round 0` or `…, Practical, Part <m>` |
| `video_maker.pipeline.units` | `unit(course, unit_id)` | From `course.yaml`, the concept map and the video plan |
| `video_maker.pipeline.plan` | `plan <unit>` | Scores from `learner/levels.json` and earlier units; reconciles with the package; `after` from topic IDs |
| `video_maker.pipeline.flow` | `take`, `run`, `seen` | Kind from the lesson line's kind field; an unknown kind fails closed; `seen` per course |

## 7. Errors, logs, and settings

| Kind | Examples | What the code does | Who sees it |
| --- | --- | --- | --- |
| Bug | A record that can't be parsed | Stops with the traceback | The agent, then the owner |
| Expected failure | A failed check, a refused event, a stale hash | One line per fault, exit 1, as both originals do | The agent, which repairs and reruns |
| Bad input from outside | A web page the Scout can't read; a malformed lesson | The Scout marks it not found; a reader fails closed with the file and line | The agent |

| Error | Raised by | When | What the caller does | What the owner sees |
| --- | --- | --- | --- | --- |
| `NotChecked` | `forge.record` | An approval comes before its check | Runs the check | Nothing |
| `Stale` | `forge.record` | A file changed after its check | Reruns the check | Nothing |
| `OutsideCourse` | `forge.course` | A write points outside the course repo, also through a symlink (the path is resolved first) | Stops | The message, as a bug |
| `BadRecord` | `forge.record`, `package_maker.record_io`, the video flow's `status.json` reader | `forge.json`, `PIPELINE.json` or `status.json` fails its schema | Stops before any write | The file and the field, as a bug |
| `WrongWriter` | `package_maker.run accept` | The writer id differs from `forge.json`'s | Refuses the acceptance | Nothing |
| `NotApproved` | `package_maker.run plan` | The curriculum is not approved, or changed after approval | Stops | The approval to give |
| `UnknownKind` | `video_maker` readers | A lesson line has no known kind | Fixes the lesson line or the plan | Nothing |
| `PlanIncomplete` | `video_maker.pipeline.plan` | A practical part is missing from the plan | Rebuilds the plan | Nothing |
| The copied errors | Both programs | As in the originals | As in the originals | The three video stops; a ruling question |

Logs: both originals print one line per fault and keep their history in records, not log files. forge does the same.
It adds no logging framework. Every record entry carries `at`, `by` and the hashes it relied on. No key, token or
learner answer is ever printed.

| Setting | What it holds | Value in the example file | Secret | Required |
| --- | --- | --- | --- | --- |
| `courses_root` | Where course repos live | `~/courses` | No | Yes |
| `drive_root` | Where video files go | `/run/media/sudhan/SHARED/forge` | No | Yes |
| `voice_key` | The Vertex AI service-account key file's path | `~/.config/forge/gcp-tts-key.json` | The file is; the path isn't | Yes |
| `draw` | The Colab switch: on, or off gentle, or off fast | `off gentle` | No | Yes |
| `chrome`, `node`, `postgres` | Paths to the outside tools | found on `PATH` | No | Yes, when a course needs them |

The example file is `settings.example.toml` in the repo. A test checks that every setting the code reads is in it.

## 8. Names and code style

| Business word | Code name | Words to avoid |
| --- | --- | --- |
| Unit | `unit`, ids `U01`… | week (outside copied comments) |
| Package Maker | `package_maker` | weekly_engine |
| Video Maker | `video_maker` | concept_shorts |
| Course repo | `course` | project, repo |
| Phase record | `forge.json`, `record` | log |
| Reviewed revision | `revision` | version |
| Theory only / theory and practicals | `theory`, `theory_practical` | |

| Thing | Rule | Sample |
| --- | --- | --- |
| Comments and docstrings | At most two lines; say what it is or why it exists | `"""The unit plan: one curriculum unit in the engine's plan shape."""` |
| Course facts | Never in code; only in the course repo | No "AI Engineering" in `src/` |

| Job | Tool | Rules or settings |
| --- | --- | --- |
| Format and lint | ruff 0.16.6, as the engine pins | The engine's `[tool.ruff]` settings |
| Type check | None, as in both originals | |
| Tests | pytest 9.0.3 | `uv run pytest -q` per member |
| Python | 3.14, as both originals | `.python-version` |

## 9. Tests

| Test | Proves | Need |
| --- | --- | --- |
| Every copied test kept, passing before and after each seam edit, run per package (`uv run pytest -q tests/<package>`) | Fidelity | N13, N14, stop rule |
| A list of dropped copied tests, by name, each with its reason | Nothing kept is lost silently | Design, Course seams |
| `skillcheck`: a missing part, parts out of order, an empty skill-card field, a dead link, a prerequisite loop each fail | The skill-file check | N2 |
| `seal`: an orphan topic, a topic taught twice, an unmarked unit, a day gap each fail | The Quality Seal check | N3 |
| `unitplan`: the same curriculum gives byte-equal plans; a theory-only unit's plan lists only the Theory and no practical gates | The parse | N3, N4 |
| A one-day theory-only unit runs to reviewed acceptance on the tiny course | Theory-only units pass the engine | N4, Astra 1 |
| A planted finding blocks acceptance until fixed (the engine's own test, kept) | Nothing accepted with an issue | N5 |
| `frames`: an unchanged sample scores at least 70 dB; a planted 100 ms timing change fails (T1) | The frame gate | N6 |
| The G5 output tests, kept | Printed output is real | N7 |
| The video checks' tests, kept; plus a malformed practical failing `linked`, and an unknown kind failing closed | Videos pass only clean | N8, Astra 2 |
| The second course's first practical stops for the owner | The watch record is per course | D4 |
| A plan missing a practical part fails; `after` equals the last concept the part's topic IDs need | Placement | N9, Astra 6 |
| No course name in `src/`; the tiny second course runs through every reader and `forge plan` with no code change | Global | N10 |
| `proof`: the overlap measure from records with known times | Side by side | N11 |
| `accept` refuses a writer id other than `forge.json`'s; `proof` finds every acceptance of the course naming the same writer | One writer | N12, Astra 6 |
| `revise`: a sent-back unit moves its acceptance aside, re-accepts, and a later unit's brief is marked to refreeze; videos follow only the new revision | Revisions | D6, Astra 3 |
| `flow`: a replay after a stop between review and video start neither loses nor doubles the hand-off | Replay | Astra 9 |
| `accept` stopped after `acceptance.json` and before the event: a rerun records the event; `revise` stopped after each of its writes: a rerun finishes the same archive and marks | Replay | Astra 3 (LLD) |
| A filled curriculum fixture goes through `forge plan`, `run plan` (the brief freeze), G2 and G6 | The unit plan feeds the engine unchanged | N3, N4, Astra 1 (LLD) |
| From a clean copy: a theory-only brief renders with no practical prompt; a SQL practical's G5 starts PostgreSQL through `pg.py` and passes; no picture check runs | The copy scope | Astra 2 (LLD) |
| From a clean checkout: the sound and word checks load their bars; every path in the installed skills resolves; `video-maker exemplar` prints each pinned benchmark | The video copy | Astra 4 (LLD) |
| `forge scout check` fails a quiz with 9 questions, a 3-choice question, a wrong difficulty step, an area with one question, and a report missing its guesses | The Scout's quiz | N1, Astra 6 (LLD) |
| A Round 1 part without `Needs:`, or naming a later concept, fails G1 | Placement source | N9, Astra 6 (LLD) |
| `run plan` refuses before `curriculum_approved`, and after the plans change | Phase guard | Astra 5 (LLD) |
| A late video completion for a sent-back revision is ignored; a malformed record and a write outside the course, also through a symlink, each raise | Lifecycles and errors | Astra 8 (LLD) |
| A full drive stops a render before it starts; a partial file is never renamed to its final name | Drive | Astra 9 |
| `record`: every event out of order, and every stale hash, is refused | The lifecycles | Section 5 |
| The boundary test | Dependency rules | Section 3 |
| The settings test | Settings | Section 7 |

T2 and T3 from the brief run as the first two tests above, on one tie each, before the full seam work starts.

## 10. Starter files

| File | Holds |
| --- | --- |
| `pyproject.toml` | One uv project with three import packages. Base dependencies are the engine's (PyYAML). A `video` dependency group holds the pipeline's pinned packages (faster-whisper, the CUDA runtime). Dev tools are pytest and ruff |
| `uv.lock` | Every package locked by hash |
| `.python-version` | 3.14 |
| `README.md` | What forge is, the four phases, and how to start a course |
| `AGENTS.md`, `CLAUDE.md` | Kept; updated for the new layout |
| `settings.example.toml` | Every setting in section 7 |
| `skills/` | The four agents' pages |
| `templates/` | The skill, curriculum, package and video templates |
| `.gitignore` | `.venv/`, voice clips, runners, drawn pieces |

The automatic checks: `uv sync --locked --group video`, `uv run ruff check`, `uv run pytest -q` over `tests/forge`,
`tests/package_maker` and `tests/video_maker`, the boundary test, and the skill-link check. `forge doctor` runs them all.

## 11. Decision notes

| Choice | Door | Note |
| --- | --- | --- |
| One uv project, three import packages, a `video` dependency group | Two-way | L1 |
| The course root is the working directory holding `course.yaml` | Two-way | L2 |
| The unit plan keeps the engine's week-plan shape | Two-way | L3 |
| Approvals are recorded by a command that quotes the owner's words | Two-way | L4 |
| Skills install as links into this repo | Two-way | L5 |
| `frames.py` copies the stage's Chrome-over-pipe driver | Two-way | L6 |

**L1 One project, a video group.** The engine needs only PyYAML; the pipeline also needs faster-whisper and CUDA, which
sit in a `video` dependency group. A uv workspace with three members was rejected: it needs a folder per member,
which breaks the approved folder map, and adds three lock scopes for no gain.

**L2 Course root.** The engine set `REPO` from its own file's place, because code and course lived in one repo. Now
the course root is the working directory, and it must hold `course.yaml`. An environment variable was rejected: it is
easy to leave pointing at the wrong course.

**L3 Week-plan shape.** The engine's brief builder, prompts and gates read the week plan's keys. Keeping the shape
means none of them changes. A new plan shape was rejected: it would touch every gate.

**L4 Approvals.** The owner says yes in the chat, and the agent runs `forge approve … --words`, as the engine's
`pause` and `ruling` commands do. A file the owner edits was rejected: it is slower and adds nothing.

**L5 Links.** A link can't drift from the repo copy. Copies checked by doctor, as the engine does, were rejected:
links make that check trivial.

**L6 Driver copy.** The programs share no code (section 3), so `frames.py` copies the stage's small driver. A shared
module was rejected: it would join the two programs.

## 12. Review findings

| Check | Where to look | Result |
| --- | --- | --- |
| Every must-have leads to a module and a public function | 2, 6 | Fail in GPT-6.2 Astra's review; Pass after fixes 1, 5, 6 |
| Every kind of data has one owner module | 2, 5 | Fail; Pass after fixes 5 and 6 (refreeze marks, tools, writer) |
| The module map has no loops, and the boundary checker rule exists | 3 | Fail; Pass after fix 7 |
| Every port has at least two adapters | 3 | No ports: one copied adapter per outside service |
| Every lifecycle has a state chart, and every change in it has a test | 5, 9 | Fail; Pass after fix 8 |
| Every write that can run twice has a key that makes it harmless | 5 | Fail; Pass after fix 3 |
| Every error has a handler and a test | 7, 9 | Fail; Pass after fix 8 |
| No secret appears in the code, the logs, or the repository | 7, 10 | Pass: gitleaks found none across forge's 559 commits; runtime logs print no key or answer by rule |
| Every one-way door has a decision note | 11 | Pass: D1, D2 in the design |

| Finding | Fixed or why it stays |
| --- | --- |
| 1. A template-valid curriculum can't produce the plan (`interview` must be a mapping; bands, tools, bugs and measured need sources) | Fixed: section 5.1 gives every key's source, type and default; two template lines change; a fixture runs through the brief freeze, G2 and G6 |
| 2. The copy drops live dependencies (`pg.py`, the `pasted` import, the website switch default, the practical prompt) | Fixed: the copy-scope rows and the clean-copy test |
| 3. An interrupted acceptance strands a unit | Fixed: `accept` reconciles; `revise` is keyed; interruption tests |
| 4. The video copy misses its bar files and its writer page points at removed files | Fixed: the bar files are package data; skill paths and `video-maker exemplar`; the clean-checkout test |
| 5. No bootstrap, no package entry guard, two owners of refreeze | Fixed: `course new` writes `course.yaml`; `run plan` checks the approval; only `run revise` writes refreeze marks |
| 6. N1, N9 and N12 lack producers | Fixed: the quiz and report check; `Needs:` lines and `concept_topics`; the writer id in `forge.json` and acceptances |
| 7. The rule table contradicts the graph; a real import cycle | Fixed: one allowed-edge list; `record_io` breaks the cycle |
| 8. Lifecycle and error tests miss reachable paths | Fixed: the video chart with voice, FIX and the watch hold; the unit chart's send-back from videos; three new tests |

## Approval

The owner approved this low-level design on 2026-11-26 (low-level-design-7), and its planning fixes with the plan (low-level-design-8).

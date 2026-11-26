# Discovery brief for curriculum_forge

Owner: Hari
Date: 2026-11-26

## The ask

The owner wants one system that takes a person from "I want to learn X" to a planned course, its study packages, and a
teaching video for every concept and practical part. The owner already has two systems that work.
- The weekly engine in ai_eng_canonical writes clean AI Engineering packages. Weeks 7 to 14 took 43 to 110 minutes each.
- The video pipeline in concept_shorts turns a package's concepts into checked 4K videos.

Both are tied to one course. forge's own earlier design built a new engine with fresh helpers and a job desk, and it
never delivered a clean week: runs 7 to 12 of W03 failed. So forge now copies the two working systems, keeps how they
work, and removes only their ties to one course. A Scout and a Designer go in front of them. Version 1 covers coding
courses and proves itself on one new course: front-end development, focused on motion design and cinematic websites.
The owner is the learner.

## Launch note

**curriculum_forge 1.0.** Tell it what you want to learn. The Scout asks about your background, gives you a short quiz
and shows your level. It then shows how many hours each course depth takes, and maps the skills you need. The Designer
turns those skills into a day-by-day curriculum, in packages of the length you pick, from one day to one month. Then
two proven engines take over:
- the Package Maker writes and checks every package;
- the Video Maker turns each package into short, cinematic teaching videos, with each practical placed right after the
  theory it needs.

Nothing reaches you with a problem. You approve the skill map and the curriculum, and the rest runs by itself.

## Questions and answers

| Question | Answer |
| --- | --- |
| Why copy two systems instead of building one? | Both already deliver clean work. forge's own engine never did. Copying keeps what works; only the course ties change. |
| Do the originals change? | No. forge copies them, and ai_eng_canonical and concept_shorts keep running untouched. |
| Why no separate Reviewer or Coach? | The Package Maker reviews every package, as the owner's engine does, and the Video Maker's checker judges every video. The owner ruled both agents out. |
| How is "nothing with a problem" kept? | Packages follow the engine's flow: a frozen brief, the gates, one review, every finding a numbered condition, one repair round, closure on the diff with at most 3 tries, and a create-once acceptance. Videos pass only with every check passed and every sheet point at 4 or more. |
| How do you prove front-end code is real? | The engine matches Python and SQL output today. forge adds a check that opens each page in a hidden browser and matches its stills and short frame strips to the recorded run. |
| Does it work for piano or history? | Not in version 1. Templates and checks for other subjects come in version 2. |
| Why does it stop for the owner at all? | Twice by design: to approve the skill map and the curriculum. The Video Maker keeps its own three stops: before paid voice work, after the first video of each kind until the owner has watched it, and for a lane that failed twice. |

## The people

- **The owner** builds forge, decides every rule, and is version 1's only user and first learner.
- **Who pays:** the owner, through the owner's own AI accounts, Google Vertex AI for the voice, and Colab for drawing.
- **Who can stop it:** the owner; the providers' limits and terms.
- Other learners come in a later version, when forge goes open source.

## Past events

- **The weekly engine** delivered Weeks 7 to 14 in 9 hours 14 minutes on 16 and 17 November, 43 to 110 minutes a week.
  It ran an orchestrator and one package generator, with a website builder alongside. A check that ran every pasted
  block (G12) slowed it from 18 November and drew more than 80 rulings. On 26 November the owner put Week 15 onward back
  on the 17 November engine (ruling 85) and paused the website and pictures (ruling 84).
- **The video pipeline** passed 49 videos. Week 6 Concept 13 went from its first picture to PASS in 110 minutes, after 35
  minutes of early works; the owner's bar is 30 minutes.
- **forge's own engine** ran W03 twelve times. Runs 7 to 11 failed on Luna (leaks, a code loop, faults). Run 12 on Sol
  was stopped. Its fresh-helper and job-desk design differed from the owner's working engine.
- **study_master** never delivered a clean package. Its Scout was slow and its votes and gates never worked: 2% of its
  maps passed on the first try.

## Word list

| Word | Meaning |
| --- | --- |
| curriculum_forge, forge | The product. |
| Phase | One of the four parts, run in order: Scout, Designer, Package Maker, Video Maker. |
| Scout | The phase that quizzes the learner, shows course depths and their hours, and writes the skill files. |
| Designer | The phase that turns the skill files into a curriculum in the template for the chosen package length. |
| Package Maker | The phase that writes the packages: the weekly engine's orchestrator, with one agent, package_generator, in its own top-level thread. |
| Video Maker | The phase that makes the videos: create_video's boss, with four agents in top-level threads (script writer, animation builder, scene builder, checker). |
| Agent | A model working in its own visible top-level thread. Never a headless session. |
| Learner | The person studying a course. In version 1, the owner. |
| Learner level | The quiz result per main area: New to it, Beginner, Practitioner, Professional, Senior or Expert. |
| Course depth | The learner's chosen size: Overview, Working, Thorough, Deep or Complete, each with an hours range. |
| Skill | One big area of the course, written as one skill file in the skill template. |
| Skill map | The course's skill files with their order and what each needs first. |
| Curriculum | The Designer's plan of the whole course, in the template for one package length. |
| Unit | One package's span: a day, a 3-day cycle, a week, a 2-week stage or a month. |
| Package | One unit's raw study files: Theory, and Practical with Answers when the unit has practicals. No pictures and no website. |
| Concept | One teaching block of a Theory, at most 500 words of prose. |
| Video | One 4K, 60 fps teaching video, for one concept or for one practical part. |
| Global | Works for any course and any unit length, with nothing hard-wired to one course. |
| Issue | Any finding from a check or a review. Any open issue blocks acceptance or a PASS. |
| Clean | A package accepted with every condition closed, or a video with judge_done PASS. |
| Proof course | Version 1's test course: front-end development, motion design and cinematic websites. |

## Goals

Version 1:
1. **The proof course runs end to end.** The Scout and Designer plan the whole front-end course. The first three
   packages and every one of their videos come out clean.
2. **Both engines are global copies.** The weekly engine and the video pipeline run inside forge, and every course
   fact comes from data, not code.
3. **The phases chain by themselves.** After the owner approves the skill map and the curriculum, packages and videos
   run on, side by side, until the asked-for packages are done. They stop only at the Video Maker's own stops.

Later versions:
4. Version 2: templates and checks for non-coding subjects, then the 16 trial courses.
5. Speed: the owner's time bars for packages and videos.
6. Open source, for other learners.

## Non-goals

- Non-coding subjects, until version 2.
- Pictures or a website inside packages. The videos carry the visuals.
- A Coach, tailoring, or a separate independent Reviewer.
- A cost cap or speed target in version 1.
- Other users, accounts or payments; packages in languages other than English.
- Changing ai_eng_canonical or concept_shorts.

## Needs

| Need | Pass test |
| --- | --- |
| N1 The Scout places the learner. | The owner's quiz has 10 to 20 questions, each with 4 choices, following the agreed difficulty rules. The report gives a level per main area and overall, every missed question with its answer, and the guesses. |
| N2 Skill files follow the skill template. | A code check finds all eight parts in order, the skill card filled, every link working, and no prerequisite loop, on every skill file. |
| N3 The curriculum follows its template. | The Designer's curriculum uses the template of the chosen length. Its Quality Seal passes by code: every topic taught on exactly one day, zero orphans, zero duplicates, and every unit marked theory only, or theory and practicals. |
| N4 Packages come from the engine's own flow. | Each of the three packages has a create-once acceptance with a sha256 manifest, every gate passed, every condition closed, and the Package Maker's review recorded. |
| N5 Nothing is accepted with an issue. | A planted finding in a test package blocks acceptance until it is fixed. |
| N6 Front-end code is real. | Every front-end code sample that shows a result is opened in a hidden browser, and its stills and frame strips match the recorded run. A planted wrong animation is caught. |
| N7 Printed code output is real. | Python and SQL blocks still match their shown output, as the engine's G5 does. |
| N8 Videos pass the pipeline's own checks. | Every video of the three packages has judge_done PASS, every sheet point at 4 or more, and every check passed. |
| N9 Practicals play after their theory. | Each practical video's place in the playing order is right after the last concept it needs, as the unit's plan maps it. |
| N10 Nothing is tied to one course. | Forge's copied code names no course (no "AI Engineering", ai_eng or LeetCode paths outside test fixtures). A second tiny test course runs through every reader and the planning steps with no code change. |
| N11 Packages and videos run side by side. | Package 1's videos start once its acceptance and review are recorded, while package 2 is being written. The records' times show the overlap. |
| N12 One writer per course. | One package_generator thread writes all of the course's packages, in order. |
| N13 The originals stay untouched. | ai_eng_canonical and concept_shorts get no commit or file change from forge's work. |
| N14 The writing styles stay as they are. | Package text passes the engine's tone and limit gates. Video scripts pass the script, copied and covered checks, written in the script writer's own style. |

## Quality needs

| What happens | Conditions | What the system must do | Number that proves it |
| --- | --- | --- | --- |
| A package is accepted | Any course, any unit length | Accept only when clean | 0 open conditions in any accepted package |
| A video is passed | Any course | Pass only when every check passes and every sheet point is 4 or more | 0 passed videos with a failed check |
| An agent works | Always | Work in a visible top-level thread | 0 headless or background model sessions |
| A course's files are stored | Always | Keep them on this machine | Only model calls, the voice request and Colab drawing leave it, as the video rules allow |
| A paid step is reached | The voice | Speak only on the owner's word | 0 lines spoken without it |

## Success measures

| Goal | User action that shows progress | Number to track |
| --- | --- | --- |
| Clean packages | The owner opens a delivered package | Share with zero issues (target 100%) |
| Clean videos | The owner watches a video | Share passed with every point at 4 or more (target 100%) |
| The course is useful | The owner keeps studying | Packages studied in the proof course |

## Risks and guesses

| Guess | Risk | How much the plan depends on it | Proof today | Test plan or result |
| --- | --- | --- | --- | --- |
| A motion page's frames can be matched run to run | Can we build it | High | Low: the video stage draws frames from time alone, but pages run on their own clocks | T1 after stage 5: one small animated page, drawn twice under a controlled clock, matched |
| The engine still passes its own tests once its course ties are removed | Can we build it | High | Medium: the ties sit in a few readers and data files | T2 after stage 5: copy the engine, remove one tie, run its tests |
| The video pipeline's readers and scoring work on forge's packages | Can we build it | High | Medium: forge's packages use the same templates | T3 after stage 5: read one accepted AI Engineering package through forge's reader with no course name in code |
| The Scout's quiz and map suit a front-end motion course | Will it work | Medium | Low: no run yet | Shown by the proof course; the owner reviews the map |
| The curriculum templates hold a real course | Will it work | Medium | Low: fill-tested on paper only | Shown by the proof course; the Quality Seal check |

## Limits

- **Deadline:** none. Quality first.
- **Money:** no cost cap in version 1. The owner's own accounts pay.
- **Tools:** T3 Code threads; the same models as the two engines; the Scout and Designer on Opus 5.5 at xhigh.
- **Process:** nothing is built until the owner types "execute". Long jobs run in the background. Tests wait until stage
  5 is approved, and the owner is asked before the build starts.
- **Rules:** no headless sessions; nothing installed less than 14 days after release; code comments at most two lines;
  ai_eng_canonical and concept_shorts are read only.

## Open questions

| Question | Who can answer | Answer or owner's choice |
| --- | --- | --- |
| The first-video-of-each-kind stop: once per kind, or once per course | Owner, with the architect | Carried to high-level design |
| Where forge keeps its videos | Architect | Carried to high-level design |
| The front-end course's own toolchain (runtime, build, libraries) | Scout, at run time | Decided by the course's skill files |

## Ideas for later

- A running learning record per learner, so scoring a unit takes seconds (from the video pipeline's own ideas).
- Practical-only packages for a learner who already knows the theory (study_master's idea; not decided).
- One package ready ahead of the learner.

## Approval

The owner approved this brief on 2026-11-26 (brief-4). It replaces the brief of 2026-11-16 and its two changes: forge
now copies the owner's two working systems and makes them global.

//! The model check: every reachable package state, with agents that pass, fail or vanish and a computer that crashes.
#![allow(clippy::expect_used, reason = "tests may unwrap")]
#![allow(
    clippy::panic,
    reason = "a broken property stops the check with its counterexample"
)]

mod common;

use std::collections::{BTreeMap, HashMap, VecDeque};

use course::{Course, PackageId};
use package::ChangeReview;
use package::{
    Action, Actor, AdmissionFacts, Closure, CommitStage, ConditionStatus, Examination, MAX_ORDERS,
    MAX_TAILORING, Package, Phase, Recordings, Repair, RepairMark, ReviewVerdict, SecondOpinion,
    SessionOutcome, StepOutcome, TailoredVersion, Tailoring, Verdict,
};
use serde_json::json;
use testkit::TempDir;

const NOW: u64 = 2_000;
const LATE: u64 = 9_000;
/// A guard: the model must stay small enough to explore in a test run.
const MAX_STATES: usize = 6_000;

/// One explored state: a copy of the course folder, and the adversary's budgets.
struct Node {
    dir: TempDir,
    refusals: u32,
    late: bool,
}

/// What the adversary does at a step: hand back an outcome, or let the deadline pass.
#[derive(Clone)]
enum Move {
    Apply(String, StepOutcome),
    DeadlinePasses,
}

fn load(dir: &TempDir, late: bool) -> (Course, Package) {
    let course = Course::open(dir.path()).expect("the copied course loads");
    let id = PackageId::parse(&course, "P01").expect("P01");
    let mut package = Package::open(&course, &id).expect("open");
    package.use_time(if late { LATE } else { NOW });
    package.use_check_versions(BTreeMap::from([(
        "lines".to_string(),
        package::CheckVersion {
            implementation_hash: LINES.to_string(),
            rule_data_hash: String::new(),
            mode: "judging".to_string(),
        },
    )]));
    (course, package)
}

/// The one check the model runs, by its version.
const LINES: &str = "model-lines";

/// A fresh lines report over exactly the package's code and drafts now.
fn lines_report(package: &Package) -> BTreeMap<String, Vec<u8>> {
    let judged: BTreeMap<&String, &String> = package
        .state()
        .index
        .iter()
        .filter(|(p, _)| p.starts_with("code/") || p.starts_with("drafts/"))
        .collect();
    let report = json!({"mode": "judging", "passed": true, "judged": judged, "findings": [],
        "implementation_hash": LINES, "rule_data_hash": ""});
    BTreeMap::from([("lines".to_string(), report.to_string().into_bytes())])
}

fn copy(dir: &TempDir) -> TempDir {
    let to = TempDir::new("model").expect("a folder");
    testkit::copy_tree(dir.path(), to.path()).expect("copy the course");
    to
}

/// A state's identity: everything that decides what can happen next, but not the history that led there.
fn key(package: &Package, refusals: u32, late: bool) -> String {
    let s = package.state();
    let content = |p: &str| {
        ["code/", "drafts/", "runs/", "delivered/", "page/"]
            .iter()
            .any(|prefix| p.starts_with(prefix))
            || (p.starts_with("tailoring/") && p.contains("/drafts/"))
    };
    let files: BTreeMap<&String, &str> = s
        .index
        .iter()
        .filter(|(p, _)| !p.starts_with("orders/"))
        .map(|(p, h)| (p, if content(p) { h.as_str() } else { "" }))
        .collect();
    let preparing = matches!(s.phase, Phase::Preparing | Phase::Paused);
    let order = package.order();
    let conditions: Vec<_> = package
        .conditions()
        .iter()
        .filter(|_| preparing)
        .map(|c| (c.number, format!("{:?}", c.status), c.tries))
        .collect();
    let counters = preparing.then_some((order.number, order.rounds, order.sessions));
    let tailoring = package.tailoring();
    let attempts: Vec<_> = tailoring
        .attempts
        .iter()
        .map(|a| a.result.clone())
        .collect();
    json!([
        s.phase,
        s.version,
        s.requested,
        refusals,
        late,
        files,
        counters,
        conditions,
        attempts,
        tailoring.newest,
        package.certificate_holds()
    ])
    .to_string()
}

fn files(pairs: &[(&str, &str)]) -> SessionOutcome {
    SessionOutcome {
        files: pairs
            .iter()
            .map(|(p, t)| ((*p).to_string(), t.as_bytes().to_vec()))
            .collect(),
    }
}

fn page(course: &Course) -> package::VerifiedPage {
    let documents = package::DOCUMENTS
        .iter()
        .map(|kind| ((*kind).to_string(), format!("# {kind}\n")))
        .collect();
    page::build(course, &documents).expect("the page verifies")
}

/// A tailored change to the theory, with a report over the whole candidate that passes or fails.
fn tailored(course: &Course, package: &Package, passed: bool, self_reviewed: bool) -> Tailoring {
    let change = format!(
        "# theory\ntailored {}\n",
        package.tailoring().attempts.len()
    );
    let files = BTreeMap::from([("drafts/theory.md".to_string(), change.into_bytes())]);
    let pending = match package.tailoring().newest {
        Some(n) => format!("delivered/v1.a{n}.pending"),
        None => "delivered/v1.pending".to_string(),
    };
    let mut judged = serde_json::Map::new();
    for (path, hash) in &package.state().index {
        if path.starts_with("code/") {
            judged.insert(path.clone(), json!(hash));
        } else if let Some(name) = path.strip_prefix(&format!("{pending}/"))
            && name.ends_with(".md")
        {
            judged.insert(format!("drafts/{name}"), json!(hash));
        }
    }
    for (path, bytes) in &files {
        judged.insert(path.clone(), json!(files::FileHash::of(bytes).to_string()));
    }
    let report = json!({"mode": "judging", "passed": passed, "judged": judged, "findings": [],
        "implementation_hash": LINES, "rule_data_hash": ""});
    let reviewer = if self_reviewed {
        "P01-tailor"
    } else {
        "P01-review"
    };
    Tailoring::Changed(TailoredVersion {
        files,
        reports: BTreeMap::from([("lines".to_string(), report.to_string().into_bytes())]),
        page: page(course),
        room: true,
        review: Some(ChangeReview {
            author_job: "P01-tailor".to_string(),
            reviewer_job: reviewer.to_string(),
            approved: true,
            evidence: "fits".to_string(),
        }),
    })
}

fn verdict(verdict: Verdict) -> Closure {
    Closure {
        verdicts: vec![ReviewVerdict {
            number: 1,
            verdict,
            evidence: "line 2".to_string(),
        }],
        ..Closure::default()
    }
}

/// Every move the adversary may make at this state.
fn moves(course: &Course, package: &Package, node: &Node) -> Vec<Move> {
    let apply = |label: &str, outcome| Move::Apply(label.to_string(), outcome);
    let run = |code: i32| {
        StepOutcome::Recorded(Recordings {
            runs: BTreeMap::from([(
                "a".repeat(64),
                json!({"exit_code": code}).to_string().into_bytes(),
            )]),
        })
    };
    let tries = package.conditions().first().map_or(0, |c| c.tries);
    let blocking: Vec<u32> = package
        .conditions()
        .iter()
        .filter(|c| matches!(c.status, ConditionStatus::Open | ConditionStatus::Edited))
        .map(|c| c.number)
        .collect();
    let repair = |text: &str| {
        let mut files =
            BTreeMap::from([("drafts/theory.md".to_string(), text.as_bytes().to_vec())]);
        for kind in ["practical", "answers"] {
            files.insert(
                format!("drafts/{kind}.md"),
                format!("# {kind}\n").into_bytes(),
            );
        }
        StepOutcome::Repaired(Repair {
            files,
            marks: blocking
                .iter()
                .map(|number| RepairMark {
                    number: *number,
                    evidence: "fixed".to_string(),
                    withdraw: false,
                })
                .collect(),
        })
    };
    let finding = json!({"document": "theory", "section": "Concept 1", "rule": "correctness",
        "what": "the sum is wrong", "fix": "fix it", "evidence": "line 2"})
    .to_string();
    let mut out = match package.next_action() {
        Action::Plan => vec![apply(
            "plan",
            StepOutcome::Planned {
                brief: b"{}".to_vec(),
            },
        )],
        Action::WriteCode => vec![
            apply(
                "code",
                StepOutcome::Session(files(&[("code/double.py", "print(6)\n")])),
            ),
            apply("code:none", StepOutcome::Session(files(&[]))),
        ],
        Action::Record => vec![apply("record:pass", run(0)), apply("record:fail", run(1))],
        Action::WriteDocument(kind) => {
            let path = format!("drafts/{kind}.md");
            let text = format!("# {kind}\n");
            let mut write = vec![apply(
                "write",
                StepOutcome::Session(files(&[(&path, &text)])),
            )];
            if kind == "theory" {
                write.push(apply("write:none", StepOutcome::Session(files(&[]))));
            }
            write
        }
        Action::Coach => vec![
            apply("coach", StepOutcome::Session(files(&[]))),
            apply(
                "coach:theory",
                StepOutcome::Session(files(&[("drafts/theory.md", "# theory\ncoached\n")])),
            ),
        ],
        Action::Examine => vec![
            apply(
                "examine:clean",
                StepOutcome::Examined(Examination {
                    reports: lines_report(package),
                    findings: Vec::new(),
                    ..Default::default()
                }),
            ),
            apply(
                "examine:finding",
                StepOutcome::Examined(Examination {
                    reports: lines_report(package),
                    findings: vec![finding],
                    ..Default::default()
                }),
            ),
        ],
        Action::Merge => vec![apply("merge", StepOutcome::Merged)],
        Action::Repair => vec![apply("repair", repair(&format!("# theory\nfix {tries}\n")))],
        Action::Close => [
            ("close:fixed", Verdict::Fixed),
            ("close:open", Verdict::StillOpen),
            ("close:withdraw", Verdict::Withdraw),
        ]
        .into_iter()
        .map(|(label, v)| {
            apply(
                label,
                StepOutcome::Closed(Closure {
                    reports: lines_report(package),
                    ..verdict(v)
                }),
            )
        })
        .collect(),
        Action::SecondReview => [true, false]
            .into_iter()
            .map(|agrees| {
                apply(
                    if agrees {
                        "second:agree"
                    } else {
                        "second:disagree"
                    },
                    StepOutcome::SecondReviewed(vec![SecondOpinion {
                        number: 1,
                        agrees,
                        evidence: "read again".to_string(),
                    }]),
                )
            })
            .collect(),
        Action::Accept => vec![apply("accept", StepOutcome::Accepted)],
        Action::Certify => vec![apply(
            "certify",
            StepOutcome::Certified { page: page(course) },
        )],
        Action::Admit => {
            let all = AdmissionFacts {
                lab_images_present: true,
                runs_replay: true,
                disk_has_room: true,
            };
            let mut admit = vec![apply("admit", StepOutcome::Admission(all))];
            if node.refusals < package::MAX_REPLAY_REFUSALS {
                let refused = AdmissionFacts {
                    runs_replay: false,
                    ..all
                };
                admit.push(apply("admit:refused", StepOutcome::Admission(refused)));
            }
            admit
        }
        Action::Commit => vec![apply(
            "commit",
            StepOutcome::Committed {
                at_unix: 1_000,
                tailor_minutes: 60,
            },
        )],
        Action::StartTailoring(_) => vec![apply("tailor:start", StepOutcome::TailoringStarted)],
        Action::Tailor(_) => vec![
            apply("tailor:none", StepOutcome::Tailored(Tailoring::NoChange)),
            apply("tailor:dead", StepOutcome::Tailored(Tailoring::Dead)),
            apply(
                "tailor:pass",
                StepOutcome::Tailored(tailored(course, package, true, false)),
            ),
            apply(
                "tailor:fail",
                StepOutcome::Tailored(tailored(course, package, false, false)),
            ),
            apply(
                "tailor:self-reviewed",
                StepOutcome::Tailored(tailored(course, package, true, true)),
            ),
        ],
        Action::Deliver => vec![apply("deliver", StepOutcome::Delivered)],
        Action::Fault(_) => vec![apply("fault", StepOutcome::Faulted)],
        Action::Resume => vec![apply("resume", StepOutcome::Resumed)],
        Action::Paused | Action::Wait | Action::Done(_) => Vec::new(),
    };
    if package.status().phase == Phase::Committed && !node.late {
        out.push(Move::DeadlinePasses);
    }
    out
}

/// P1: every delivered document is the certified one, or a tailored change whose whole package passed.
fn only_certified_bytes(package: &Package) -> bool {
    let certificate: package::Certificate =
        serde_json::from_slice(&package.read("certificate.json").expect("a certificate"))
            .expect("it parses");
    let record = package.tailoring();
    package::DOCUMENTS.iter().all(|kind| {
        let delivered = &package.state().index[&format!("delivered/v1/{kind}.md")];
        let certified = certificate.files.get(&format!("drafts/{kind}.md")) == Some(delivered);
        let tailored = record.attempts.iter().any(|a| {
            a.result.as_deref() == Some("changed")
                && package
                    .state()
                    .index
                    .get(&format!("tailoring/a{}/drafts/{kind}.md", a.number))
                    == Some(delivered)
        });
        certified || tailored
    }) && delivered_page_is_certified(package, &certificate)
}

/// P1 for the page, and P6 for tailoring: the delivered page is one a certificate binds, and every delivered
/// change was approved by a Reviewer that didn't write it.
fn delivered_page_is_certified(package: &Package, certificate: &package::Certificate) -> bool {
    let delivered = &package.state().index["delivered/v1/page.html"];
    let record = package.tailoring();
    let newest = record.newest;
    let page = |c: &package::Certificate| c.files.get("page/page.html") == Some(delivered);
    match newest {
        None => page(certificate),
        Some(n) => {
            let read = |name: &str| {
                package
                    .read(&format!("tailoring/a{n}/{name}"))
                    .expect("a changed attempt keeps its record")
            };
            let tailored: package::Certificate =
                serde_json::from_slice(&read("certificate.json")).expect("it parses");
            let review: ChangeReview =
                serde_json::from_slice(&read("review.json")).expect("it parses");
            page(&tailored) && review.approved && review.author_job != review.reviewer_job
        }
    }
}

#[test]
fn model_check_holds_p1_to_p6() {
    let (start, course, id) = common::open();
    let mut first = Package::open(&course, &id).expect("open");
    first.request().expect("the learner asks");
    drop(first);
    let root = Node {
        dir: copy(&start),
        refusals: 0,
        late: false,
    };
    let (_c, package) = load(&root.dir, false);
    let root_key = key(&package, 0, false);
    let mut seen_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut edges: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut phase_of: HashMap<String, Phase> = HashMap::new();
    seen_keys.insert(root_key.clone());
    let mut queue = VecDeque::from([(root_key, root)]);
    while let Some((here, node)) = queue.pop_front() {
        let node = &node;
        assert!(
            edges.len() < MAX_STATES,
            "the model grew past {MAX_STATES} states; trim the adversary before it fills the disk"
        );
        let (course, package) = load(&node.dir, node.late);
        let phase = package.status().phase;
        phase_of.insert(here.clone(), phase);
        assert!(
            package.tailoring().attempts.len() <= MAX_TAILORING as usize,
            "P2: tailoring"
        );
        assert!(package.order().number <= MAX_ORDERS, "P2: orders");
        for c in package.conditions() {
            if c.status == ConditionStatus::Closed {
                let last = c.log.last().expect("a closed condition has its log");
                assert_eq!(
                    last.by,
                    Actor::Engine,
                    "P6: only the engine closes, on a check or the Reviewer"
                );
            }
        }
        if phase == Phase::Delivered {
            assert!(only_certified_bytes(&package), "P1 broken at {}", here);
        }
        let mut out = Vec::new();
        let mut found: Vec<(String, Node)> = Vec::new();
        for step in moves(&course, &package, node) {
            let (label, next) = match step {
                Move::DeadlinePasses => {
                    let next = Node {
                        dir: copy(&node.dir),
                        refusals: node.refusals,
                        late: true,
                    };
                    ("deadline".to_string(), next)
                }
                Move::Apply(label, outcome) => {
                    let refused = label == "admit:refused";
                    let next = Node {
                        dir: copy(&node.dir),
                        refusals: node.refusals + u32::from(refused),
                        late: node.late,
                    };
                    let (_c2, mut moved) = load(&next.dir, next.late);
                    if label == "commit" {
                        assert!(
                            moved.certificate_holds(),
                            "P5: commit only with a valid certificate"
                        );
                    }
                    moved
                        .apply(outcome.clone())
                        .unwrap_or_else(|e| panic!("{label} at {here}: {e}"));
                    let crashed = copy(&node.dir);
                    let (_c3, mut cut) = load(&crashed, next.late);
                    let stage = if label == "deliver" {
                        CommitStage::FirstFileRenamed
                    } else {
                        CommitStage::JournalWritten
                    };
                    cut.apply_until(outcome, stage).expect("a step cut short");
                    drop(cut);
                    let (_c4, recovered) = load(&crashed, next.late);
                    assert_eq!(
                        key(&recovered, next.refusals, next.late),
                        key(&moved, next.refusals, next.late),
                        "a crash during {label} must recover to the same state"
                    );
                    (label, next)
                }
            };
            let (_c5, after) = load(&next.dir, next.late);
            let there = key(&after, next.refusals, next.late);
            if seen_keys.insert(there.clone()) {
                found.push((there.clone(), next));
            }
            out.push((label, there));
        }
        queue.extend(found);
        edges.insert(here, out);
    }
    let ends: Vec<&String> = edges
        .iter()
        .filter(|(_, o)| o.is_empty())
        .map(|(k, _)| k)
        .collect();
    for end in &ends {
        assert!(
            matches!(phase_of[*end], Phase::Delivered | Phase::Paused),
            "P3: a run stopped in {:?}",
            phase_of[*end]
        );
    }
    let mut colour: HashMap<&String, u8> = HashMap::new();
    for root in edges.keys() {
        if colour.contains_key(root) {
            continue;
        }
        let mut stack = vec![(root, 0usize)];
        colour.insert(root, 1);
        while let Some((at, i)) = stack.pop() {
            match edges[at].get(i) {
                Some((label, to)) => {
                    stack.push((at, i + 1));
                    match colour.get(to) {
                        Some(1) => panic!("P3: an endless run through {label}"),
                        Some(_) => {}
                        None => {
                            colour.insert(to, 1);
                            stack.push((to, 0));
                        }
                    }
                }
                None => {
                    colour.insert(at, 2);
                }
            }
        }
    }
    let after_commit: Vec<&String> = phase_of
        .iter()
        .filter(|(_, p)| **p == Phase::Committed)
        .map(|(k, _)| k)
        .collect();
    assert!(!after_commit.is_empty(), "the check must reach a commit");
    let mut seen: Vec<&String> = after_commit.clone();
    let mut i = 0;
    while let Some(at) = seen.get(i).copied() {
        i += 1;
        for (_, to) in &edges[at] {
            if !seen.contains(&to) {
                seen.push(to);
            }
        }
    }
    for at in seen {
        if edges[at].is_empty() {
            assert_eq!(
                phase_of[at],
                Phase::Delivered,
                "P4: every end after commit is Delivered"
            );
        }
    }
    assert!(
        phase_of.values().any(|p| *p == Phase::Delivered),
        "the check must reach a delivery"
    );
    assert!(
        edges.len() > 100,
        "the model explored only {} states",
        edges.len()
    );
}

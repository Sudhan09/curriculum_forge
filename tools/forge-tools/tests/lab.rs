//! The lab image: the course's pinned Python image with the test tools and every tool the weeks so far name.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::fs;

use course::{Course, PackageId};
use forge_tools::lab::{build, pin, recipe};
use serde_json::Value;

/// The fixture course with a second week, P02, whose plan lists these tools.
fn two_weeks(tools: &[&str]) -> (testkit::TempDir, Course) {
    let dir = testkit::fixture_course("course-mini").expect("copy the fixture course");
    let plans = dir.path().join("design/curriculum");
    let mut plan: Value =
        serde_json::from_str(&fs::read_to_string(plans.join("P01.json")).expect("P01's plan"))
            .expect("P01's plan is JSON");
    plan["id"] = "P02".into();
    plan["tools"] = tools.iter().map(|t| Value::from(*t)).collect();
    fs::write(plans.join("P02.json"), plan.to_string()).expect("P02's plan");
    fs::write(
        plans.join("curriculum.json"),
        r#"{"schema": 1, "packages": [{"id": "P01", "title": "Double"}, {"id": "P02", "title": "Halve"}]}"#,
    )
    .expect("the curriculum");
    let course = Course::open(dir.path()).expect("the course loads");
    (dir, course)
}

#[test]
fn the_lab_image_holds_the_weeks_tools_and_refuses_a_clash() {
    let (_dir, course) = two_weeks(&["numpy==2.5.3", "httpx==0.28.1"]);
    let p01 = PackageId::parse(&course, "P01").expect("P01");
    let p02 = PackageId::parse(&course, "P02").expect("P02");
    let base = &course.lab().images["python"];
    assert_eq!(
        recipe(&course, &p01).expect("P01's recipe"),
        format!(
            "FROM {base}\nENV PIP_DISABLE_PIP_VERSION_CHECK=1\nRUN [\"pip\",\"install\",\"--no-cache-dir\",\
             \"--only-binary=:all:\",\"httpx==0.28.1\",\"pytest==9.2.0\",\"pytest-asyncio==1.4.1\",\"tenacity==9.1.4\"]\n"
        ),
        "only the weeks up to P01, one word per library, run without a shell"
    );
    assert!(
        recipe(&course, &p02)
            .expect("P02's recipe")
            .contains("\"httpx==0.28.1\",\"numpy==2.5.3\",\"pytest==9.2.0\""),
        "a library two weeks pin alike is installed once"
    );

    let (_dir, extras) = two_weeks(&["HTTPX[http2]==0.28.1", "uvicorn[standard]==0.38.0"]);
    let p02 = PackageId::parse(&extras, "P02").expect("P02");
    let made = recipe(&extras, &p02).expect("extras are a valid pin");
    assert!(
        made.contains("\"httpx[http2]==0.28.1\"") && made.contains("\"uvicorn[standard]==0.38.0\""),
        "a later week's extras join the library's one pin: {made}"
    );

    let (_dir, clash) = two_weeks(&["httpx==0.27.0"]);
    let p02 = PackageId::parse(&clash, "P02").expect("P02");
    let error = recipe(&clash, &p02)
        .expect_err("two versions of httpx")
        .to_string();
    assert!(
        error.contains("httpx==0.28.1") && error.contains("httpx==0.27.0"),
        "{error}"
    );

    for loose in [
        "numpy",
        "numpy==2.5.3;true",
        "--index-url==x",
        "numpy==2.5.3 && true",
        "numpy[a;b]==2.5.3",
        "numpy[]==2.5.3",
    ] {
        let (_dir, course) = two_weeks(&[loose]);
        let p02 = PackageId::parse(&course, "P02").expect("P02");
        let error = recipe(&course, &p02).expect_err(loose).to_string();
        assert!(
            error.contains("isn't pinned to one version"),
            "{loose}: {error}"
        );
    }
    let (_dir, loose) = two_weeks(&["numpy"]);
    let p02 = PackageId::parse(&loose, "P02").expect("P02");
    let error = recipe(&loose, &p02)
        .expect_err("an unpinned tool")
        .to_string();
    assert!(
        error.contains("P02's tool numpy isn't pinned to one version"),
        "{error}"
    );
}

#[test]
fn pinning_the_built_image_changes_only_the_labs_python_image() {
    let (dir, course) = two_weeks(&[]);
    let before = course.lab().clone();
    let image = format!("localhost/forge-lab:p02@sha256:{}", "d".repeat(64));
    pin(dir.path(), &image).expect("the lab is pinned");
    let after = Course::open(dir.path())
        .expect("the course loads")
        .lab()
        .clone();
    assert_eq!(after.images["python"], image);
    assert_eq!(after.services.len(), before.services.len());
    assert_eq!(after.run_seconds, before.run_seconds);
    assert_eq!(after.network, before.network);
}

#[test]
fn a_build_pins_the_digest_of_its_own_image_not_whatever_the_tag_names_now() {
    let (dir, course) = two_weeks(&[]);
    let p02 = PackageId::parse(&course, "P02").expect("P02");
    let own = "e".repeat(64);
    let tool = dir.path().join("fake-podman");
    fs::write(
        &tool,
        format!(
            "#!/bin/sh\n\
             if [ \"$1\" = build ]; then\n  cat > /dev/null\n  \
             while [ $# -gt 0 ]; do [ \"$1\" = --iidfile ] && echo sha256:{id} > \"$2\"; shift; done\n  exit 0\nfi\n\
             for last; do :; done\n\
             case \"$last\" in sha256:{id}) echo sha256:{own};; *) echo sha256:{other};; esac\n",
            id = "b".repeat(64),
            other = "f".repeat(64),
        ),
    )
    .expect("the fake container tool");
    let mut permissions = fs::metadata(&tool).expect("its metadata").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    fs::set_permissions(&tool, permissions).expect("make it runnable");

    let image = build(&course, &p02, &tool.to_string_lossy()).expect("the lab is built");
    assert_eq!(image, format!("localhost/forge-lab:p02@sha256:{own}"));
    let after = Course::open(dir.path()).expect("the course loads");
    assert_eq!(after.lab().images["python"], image);
}

/// A container tool whose build writes this id after a pause, and whose inspect answers each id with its own digest.
fn fake_tool(dir: &std::path::Path, id: &str, pause: &str) -> String {
    let tool = dir.join("fake-podman");
    fs::write(
        &tool,
        format!(
            "#!/bin/sh\n\
             if [ \"$1\" = build ]; then\n  cat > /dev/null\n  sleep {pause}\n  \
             while [ $# -gt 0 ]; do [ \"$1\" = --iidfile ] && echo sha256:{id} > \"$2\"; shift; done\n  sleep 1\n  exit 0\nfi\n\
             for last; do :; done\n\
             echo \"$last\"\n"
        ),
    )
    .expect("the fake container tool");
    let mut permissions = fs::metadata(&tool).expect("its metadata").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    fs::set_permissions(&tool, permissions).expect("make it runnable");
    tool.to_string_lossy().to_string()
}

#[test]
fn two_builds_at_once_each_pin_their_own_image() {
    let (first_dir, first) = two_weeks(&[]);
    let (second_dir, second) = two_weeks(&[]);
    let (a, c) = ("a".repeat(64), "c".repeat(64));
    let first_tool = fake_tool(first_dir.path(), &a, "0");
    let second_tool = fake_tool(second_dir.path(), &c, "0.3");
    let (one, two) = std::thread::scope(|scope| {
        let one = scope.spawn(|| {
            let p02 = PackageId::parse(&first, "P02").expect("P02");
            build(&first, &p02, &first_tool)
        });
        let two = scope.spawn(|| {
            let p02 = PackageId::parse(&second, "P02").expect("P02");
            build(&second, &p02, &second_tool)
        });
        (
            one.join().expect("first build"),
            two.join().expect("second build"),
        )
    });
    assert_eq!(
        one.expect("built"),
        format!("localhost/forge-lab:p02@sha256:{a}")
    );
    assert_eq!(
        two.expect("built"),
        format!("localhost/forge-lab:p02@sha256:{c}")
    );
}

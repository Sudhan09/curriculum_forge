//! Repository rules the compiler can't enforce, checked over the whole workspace.
#![allow(clippy::expect_used, reason = "tests may unwrap")]

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The product crates; testkit may use every one of them.
const PRODUCT: &[&str] = &[
    "files",
    "course",
    "recording",
    "package",
    "checks",
    "page",
    "agents",
    "runs",
    "engine",
    "forge",
];

/// Each workspace crate and the project crates its normal dependencies may name (low-level design 3).
const ALLOWED: &[(&str, &[&str])] = &[
    ("files", &[]),
    ("course", &["files"]),
    ("recording", &[]),
    ("package", &["course", "files"]),
    ("checks", &["package", "course", "recording"]),
    ("page", &["package", "course", "recording"]),
    ("agents", &["package", "course", "files"]),
    ("runs", &["recording", "course", "package", "files"]),
    (
        "engine",
        &[
            "package",
            "course",
            "recording",
            "checks",
            "page",
            "agents",
            "runs",
            "files",
        ],
    ),
    (
        "forge",
        &["engine", "package", "course", "agents", "runs", "files"],
    ),
    (
        "forge-tools",
        &["course", "checks", "agents", "recording", "files"],
    ),
    ("testkit", PRODUCT),
    ("repo-tests", &[]),
];

/// The repository's root folder, one level above this package.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// One dependency line of a workspace crate, as cargo metadata reports it.
struct Dependency {
    user: String,
    used: String,
    kind: String,
}

/// The workspace crates' names and every dependency they declare on another workspace crate.
fn workspace() -> (Vec<String>, Vec<Dependency>) {
    let root = repo_root();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .expect("cargo metadata starts");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON");
    let packages = metadata["packages"]
        .as_array()
        .expect("cargo metadata lists packages");
    let names: Vec<String> = packages
        .iter()
        .map(|p| p["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    let mut dependencies = Vec::new();
    for package in packages {
        for dependency in package["dependencies"].as_array().into_iter().flatten() {
            let used = dependency["name"].as_str().unwrap_or_default();
            if names.iter().any(|n| n == used) {
                dependencies.push(Dependency {
                    user: package["name"].as_str().unwrap_or_default().to_owned(),
                    used: used.to_owned(),
                    kind: dependency["kind"].as_str().unwrap_or("normal").to_owned(),
                });
            }
        }
    }
    (names, dependencies)
}

#[test]
fn every_crate_uses_only_its_allowed_crates() {
    let (names, dependencies) = workspace();
    let mut broken = Vec::new();
    for (module, _) in ALLOWED {
        if !names.iter().any(|n| n == module) {
            broken.push(format!(
                "{module} has a row in ALLOWED but no crate in the workspace"
            ));
        }
    }
    for name in &names {
        if !ALLOWED.iter().any(|(module, _)| module == name) {
            broken.push(format!(
                "{name} is in the workspace but has no row in ALLOWED"
            ));
        }
    }
    for d in dependencies.iter().filter(|d| d.kind != "dev") {
        let allowed = ALLOWED
            .iter()
            .find(|(module, _)| *module == d.user)
            .map_or(&[][..], |(_, a)| *a);
        if !allowed.contains(&d.used.as_str()) {
            broken.push(format!(
                "{} uses {} as a {} dependency, which low-level design 3 forbids",
                d.user, d.used, d.kind
            ));
        }
    }
    assert!(
        broken.is_empty(),
        "module boundaries broken:\n{}",
        broken.join("\n")
    );
}

#[test]
fn testkit_is_only_a_dev_dependency() {
    let (_, dependencies) = workspace();
    let broken: Vec<String> = dependencies
        .iter()
        .filter(|d| d.used == "testkit" && d.kind != "dev")
        .map(|d| format!("{} lists testkit as a {} dependency", d.user, d.kind))
        .collect();
    assert!(
        broken.is_empty(),
        "testkit must be a dev-dependency only:\n{}",
        broken.join("\n")
    );
}

/// Folders the comment rule never reads: build output and installed packages.
const SKIPPED_FOLDERS: &[&str] = &["target", "node_modules", "dist", "__pycache__"];

/// Words that start a TypeScript statement, never a method.
const TYPESCRIPT_STATEMENTS: &[&str] = &[
    "if", "for", "while", "switch", "catch", "with", "return", "new", "await", "typeof", "else",
    "do", "try", "throw", "yield", "delete", "void", "super", "this", "import",
];

/// The languages the owner's comment rule covers.
#[derive(Clone, Copy)]
enum Language {
    Rust,
    TypeScript,
    Python,
}

/// A file's language from its extension; None for files the rule skips.
fn language(path: &Path) -> Option<Language> {
    match path.extension()?.to_str()? {
        "rs" => Some(Language::Rust),
        "ts" | "tsx" | "mts" | "cts" => Some(Language::TypeScript),
        "py" => Some(Language::Python),
        _ => None,
    }
}

/// Each function or type whose comment holds more than two lines of text, as (line, text lines).
fn long_comments(language: Language, source: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = source.lines().collect();
    match language {
        Language::Rust => c_style_long_comments(&lines, is_rust_declaration),
        Language::TypeScript => c_style_long_comments(&lines, is_typescript_declaration),
        Language::Python => python_long_comments(&lines),
    }
}

/// The comment rule for languages with // and /* */ comments, where attributes may sit between.
fn c_style_long_comments(lines: &[&str], is_declaration: fn(&str) -> bool) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut held = 0;
    let mut index = 0;
    while let Some(raw) = lines.get(index) {
        let line = raw.trim();
        let mut next = index + 1;
        if line.is_empty() || line.starts_with("//!") {
            held = 0;
        } else if line.starts_with("/*") {
            next = block_comment_end(lines, index) + 1;
            held = if line.starts_with("/*!") {
                0
            } else {
                held + text_lines(lines.get(index..next).unwrap_or_default())
            };
        } else if line.starts_with("//") {
            held += usize::from(has_text(line));
        } else if line.starts_with("#[") || line.starts_with('@') {
            next = bracket_end(lines, index) + 1;
        } else {
            if held > 2 && is_declaration(line) {
                found.push((index + 1, held));
            }
            held = 0;
        }
        index = next;
    }
    found
}

/// The comment rule for Python: # lines above a def or class, and its docstring.
fn python_long_comments(lines: &[&str]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut held = 0;
    let mut index = 0;
    while let Some(raw) = lines.get(index) {
        let line = raw.trim();
        let mut next = index + 1;
        if line.is_empty() {
            held = 0;
        } else if line.starts_with('#') {
            held += usize::from(has_text(line));
        } else if line.starts_with('@') {
            next = bracket_end(lines, index) + 1;
        } else if is_python_declaration(line) {
            if held > 2 {
                found.push((index + 1, held));
            }
            held = 0;
            let signature_end = bracket_end(lines, index);
            next = signature_end + 1;
            let opens_body = lines.get(signature_end).is_some_and(|l| {
                let code = l.split_once(" #").map_or(*l, |(code, _)| code);
                code.trim_end().ends_with(':')
            });
            if let Some((start, end)) = opens_body.then(|| docstring(lines, next)).flatten() {
                let docstring_lines = text_lines(lines.get(start..=end).unwrap_or_default());
                if docstring_lines > 2 {
                    found.push((index + 1, docstring_lines));
                }
                next = end + 1;
            }
        } else {
            held = 0;
            next = triple_quote_end(lines, index) + 1;
        }
        index = next;
    }
    found
}

/// Whether a comment line holds words, not only comment marks and quotes.
fn has_text(line: &str) -> bool {
    !line
        .trim_matches(|c: char| c.is_whitespace() || "/*!#\"'".contains(c))
        .is_empty()
}

/// How many lines of a comment hold words.
fn text_lines(lines: &[&str]) -> usize {
    lines.iter().filter(|line| has_text(line)).count()
}

/// The line that closes the block comment opened on line `start`.
fn block_comment_end(lines: &[&str], start: usize) -> usize {
    let opened = lines
        .get(start)
        .map_or("", |l| l.trim_start().get(2..).unwrap_or(""));
    if opened.contains("*/") {
        return start;
    }
    (start + 1..lines.len())
        .find(|&n| lines.get(n).is_some_and(|l| l.contains("*/")))
        .unwrap_or(lines.len().saturating_sub(1))
}

/// The line where brackets opened on line `start` close: the end of an attribute or a signature.
fn bracket_end(lines: &[&str], start: usize) -> usize {
    let mut depth = 0_i32;
    for (index, line) in lines.iter().enumerate().skip(start) {
        for c in line.chars() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        if depth <= 0 {
            return index;
        }
    }
    lines.len().saturating_sub(1)
}

/// The first and last line of the docstring that opens a body at line `start`, if it has one.
fn docstring(lines: &[&str], start: usize) -> Option<(usize, usize)> {
    let first =
        (start..lines.len()).find(|&n| lines.get(n).is_some_and(|l| !l.trim().is_empty()))?;
    let line = lines
        .get(first)?
        .trim()
        .trim_start_matches(['r', 'R', 'u', 'U']);
    for quote in ["\"\"\"", "'''"] {
        if let Some(rest) = line.strip_prefix(quote) {
            if rest.contains(quote) {
                return Some((first, first));
            }
            let end = (first + 1..lines.len())
                .find(|&n| lines.get(n).is_some_and(|l| l.contains(quote)))?;
            return Some((first, end));
        }
    }
    (line.starts_with('"') || line.starts_with('\'')).then_some((first, first))
}

/// The line that closes a triple-quoted string left open on line `start`, or `start` itself.
fn triple_quote_end(lines: &[&str], start: usize) -> usize {
    let line = lines.get(start).copied().unwrap_or_default();
    for quote in ["\"\"\"", "'''"] {
        if line.matches(quote).count() % 2 == 1 {
            return (start + 1..lines.len())
                .find(|&n| lines.get(n).is_some_and(|l| l.contains(quote)))
                .unwrap_or(lines.len().saturating_sub(1));
        }
    }
    start
}

/// Whether a Python line starts a def or a class.
fn is_python_declaration(line: &str) -> bool {
    let line = line.strip_prefix("async ").unwrap_or(line);
    line.starts_with("def ") || line.starts_with("class ")
}

/// Whether a Rust line starts a function or a type: fn, struct, enum, union, trait or type.
fn is_rust_declaration(line: &str) -> bool {
    const QUALIFIERS: [&str; 6] = [
        "const ",
        "async ",
        "unsafe ",
        "default ",
        "extern \"C\" ",
        "extern ",
    ];
    let mut rest = line;
    if let Some(after) = rest.strip_prefix("pub(") {
        rest = after.split_once(')').map_or("", |(_, r)| r);
    } else if let Some(after) = rest.strip_prefix("pub ") {
        rest = after;
    }
    rest = rest.trim_start();
    while let Some(after) = QUALIFIERS.iter().find_map(|q| rest.strip_prefix(q)) {
        rest = after.trim_start();
    }
    ["fn ", "struct ", "enum ", "union ", "trait ", "type "]
        .iter()
        .any(|keyword| rest.starts_with(keyword))
}

/// Whether a TypeScript line starts a function, class, interface, enum, type alias or method.
fn is_typescript_declaration(line: &str) -> bool {
    const EXPORTS: [&str; 3] = ["export", "default", "declare"];
    const MEMBERS: [&str; 10] = [
        "abstract",
        "async",
        "public",
        "private",
        "protected",
        "static",
        "readonly",
        "override",
        "get",
        "set",
    ];
    let mut rest = line;
    let mut is_member = false;
    while let Some((word, after)) = rest.split_once(' ') {
        if MEMBERS.contains(&word) {
            is_member = true;
        } else if !EXPORTS.contains(&word) {
            break;
        }
        rest = after.trim_start();
    }
    let name_end = rest
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(rest.len());
    let (word, after) = rest.split_at(name_end);
    match word {
        "function" | "class" | "interface" | "enum" => true,
        "type" => after
            .trim_start()
            .starts_with(|c: char| c.is_alphabetic() || c == '_' || c == '$'),
        "const" if after.trim_start().starts_with("enum ") => true,
        "const" | "let" | "var" => is_arrow_function(after),
        "" => false,
        _ if TYPESCRIPT_STATEMENTS.contains(&word) => false,
        _ => is_method(after, is_member),
    }
}

/// Whether the rest of a TypeScript const, let or var line assigns a function.
fn is_arrow_function(after_keyword: &str) -> bool {
    let Some((declared, value)) = after_keyword.split_once(" = ") else {
        return false;
    };
    let value = value.trim_start();
    let value = value.strip_prefix("async ").unwrap_or(value);
    if value.starts_with("function") {
        return true;
    }
    if value.starts_with('(') || value.starts_with('<') {
        return value.contains("=>") || value.trim_end().ends_with('(');
    }
    let name_end = value
        .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(value.len());
    !declared.trim().is_empty()
        && name_end > 0
        && value
            .get(name_end..)
            .is_some_and(|tail| tail.trim_start().starts_with("=>"))
}

/// Whether the rest of a TypeScript line after a name is a method's signature with its body.
fn is_method(after_name: &str, is_member: bool) -> bool {
    let after = after_name.trim_start();
    let parameters = if after.starts_with('<') {
        after
            .find('(')
            .and_then(|i| after.get(i..))
            .unwrap_or_default()
    } else {
        after
    };
    if !parameters.starts_with('(') {
        return false;
    }
    if is_member {
        return true;
    }
    let Some(tail) = parameters.rfind(')').and_then(|i| parameters.get(i + 1..)) else {
        return false;
    };
    let tail = tail.trim();
    !parameters.contains("=>") && tail.ends_with('{') && (tail == "{" || tail.starts_with(':'))
}

/// The Rust, TypeScript and Python files under `folder`, outside hidden, built and installed folders.
fn source_files(folder: &Path, files: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder).expect("a repository folder reads");
    for entry in entries {
        let entry = entry.expect("a folder entry reads");
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let kind = entry.file_type().expect("a folder entry's type reads");
        if kind.is_dir() && !name.starts_with('.') && !SKIPPED_FOLDERS.contains(&name.as_ref()) {
            source_files(&path, files);
        } else if kind.is_file() && language(&path).is_some() {
            files.push(path);
        }
    }
}

#[test]
fn only_page_seals_a_verified_page() {
    let root = repo_root();
    let mut files = Vec::new();
    source_files(&root, &mut files);
    let sealing = concat!("sealed_by_page", "(");
    let allowed = [
        root.join("crates/page/src"),
        root.join("crates/package/src"),
    ];
    let broken: Vec<String> = files
        .iter()
        .filter(|f| f.extension().is_some_and(|e| e == "rs"))
        .filter(|f| !allowed.iter().any(|a| f.starts_with(a)))
        .filter(|f| std::fs::read_to_string(f).is_ok_and(|t| t.contains(sealing)))
        .map(|f| f.display().to_string())
        .collect();
    assert!(
        broken.is_empty(),
        "only page::build may make a VerifiedPage, but these files do: {broken:?}"
    );
}

#[test]
fn every_function_and_type_comment_is_at_most_two_lines() {
    let root = repo_root();
    let mut files = Vec::new();
    source_files(&root, &mut files);
    files.sort();
    assert!(
        files.iter().any(|f| f.ends_with("tests/repo_rules.rs")),
        "the comment rule found no source files under {}",
        root.display()
    );
    let mut broken = Vec::new();
    for file in &files {
        let Some(language) = language(file) else {
            continue;
        };
        let source = std::fs::read_to_string(file).expect("a source file reads as UTF-8");
        let shown = file
            .strip_prefix(&root)
            .unwrap_or(file)
            .display()
            .to_string();
        for (line, held) in long_comments(language, &source) {
            broken.push(format!("{shown}:{line}: a {held}-line comment"));
        }
    }
    assert!(
        broken.is_empty(),
        "a comment on a function or type is at most two lines (owner's rule):\n{}",
        broken.join("\n")
    );
}

#[test]
fn a_planted_long_comment_is_caught_in_rust_typescript_and_python() {
    let rust = concat!(
        "/// One.\n",
        "/// Two.\n",
        "/// Three.\n",
        "#[derive(Debug)]\n",
        "pub struct Planted;\n",
        "// One.\n",
        "// Two.\n",
        "// Three.\n",
        "pub(crate) async fn planted() {}\n",
        "/** One.\n",
        " * Two.\n",
        " * Three. */\n",
        "fn block() {}\n",
        "/// One.\n",
        "#[allow(\n",
        "    dead_code,\n",
        ")]\n",
        "/// Two.\n",
        "/// Three.\n",
        "enum Split {}\n",
    );
    let typescript = concat!(
        "/**\n",
        " * One.\n",
        " * Two.\n",
        " * Three.\n",
        " */\n",
        "export function planted(): void {}\n",
        "// One.\n",
        "// Two.\n",
        "// Three.\n",
        "export const draw = (name: string): string => name;\n",
        "class Holder {\n",
        "    // One.\n",
        "    // Two.\n",
        "    // Three.\n",
        "    private hold(): void {}\n",
        "}\n",
    );
    let python = concat!(
        "# One.\n",
        "# Two.\n",
        "# Three.\n",
        "@decorator\n",
        "def planted():\n",
        "    pass\n",
        "class Planted:\n",
        "    \"\"\"One.\n",
        "    Two.\n",
        "    Three.\n",
        "    \"\"\"\n",
    );
    assert_eq!(
        long_comments(Language::Rust, rust),
        [(5, 3), (9, 3), (13, 3), (20, 3)]
    );
    assert_eq!(
        long_comments(Language::TypeScript, typescript),
        [(6, 3), (10, 3), (15, 3)]
    );
    assert_eq!(long_comments(Language::Python, python), [(5, 3), (7, 3)]);
}

#[test]
fn short_comments_and_comments_inside_bodies_pass() {
    let rust = concat!(
        "//! A module comment.\n",
        "//! It may run long.\n",
        "//! It holds three lines.\n",
        "/// One.\n",
        "///\n",
        "/// Two.\n",
        "fn short() {\n",
        "    // A comment inside a body.\n",
        "    // It explains one step.\n",
        "    // It may run long.\n",
        "    let total = 1;\n",
        "}\n",
        "// A section note.\n",
        "// It runs long.\n",
        "// It holds three lines.\n",
        "\n",
        "fn after_blank() {}\n",
    );
    let typescript = concat!(
        "/** One. */\n",
        "export function short(): void {}\n",
        "// One.\n",
        "// Two.\n",
        "// Three.\n",
        "const total = (1 + 2) * 3;\n",
        "// One.\n",
        "// Two.\n",
        "// Three.\n",
        "describe(\"draw\", () => {\n",
        "});\n",
    );
    let python = concat!(
        "def short():\n",
        "    \"\"\"One line.\"\"\"\n",
        "    # One.\n",
        "    # Two.\n",
        "    # Three.\n",
        "    total = 1\n",
        "SAMPLE = \"\"\"\n",
        "# One.\n",
        "# Two.\n",
        "# Three.\n",
        "def inside_a_string():\n",
        "\"\"\"\n",
    );
    assert_eq!(long_comments(Language::Rust, rust), []);
    assert_eq!(long_comments(Language::TypeScript, typescript), []);
    assert_eq!(long_comments(Language::Python, python), []);
}

/// Each generated schema file and its text, made from the Rust types.
fn generated_schemas() -> Vec<(String, String)> {
    let mut schemas = vec![(
        "schemas/recording.schema.json".to_string(),
        recording::schema_json(),
    )];
    for job in agents::JOBS {
        schemas.push((
            format!("schemas/replies/{}.schema.json", job.role()),
            agents::reply::schema_json(job),
        ));
    }
    schemas
}

/// The file names in a folder of the repository.
fn names_in(folder: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(repo_root().join(folder))
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn every_job_has_one_brief_and_one_reply_schema_and_nothing_else() {
    let mut roles: Vec<String> = agents::JOBS.iter().map(agents::AgentJob::role).collect();
    roles.sort();
    let with = |suffix: &str| {
        roles
            .iter()
            .map(|r| format!("{r}{suffix}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(names_in("briefs"), with(".md"));
    assert_eq!(names_in("schemas/replies"), with(".schema.json"));
}

#[test]
fn generated_schemas_are_current() {
    let write = std::env::var("FORGE_WRITE_SCHEMAS").is_ok_and(|v| v == "1");
    for (path, fresh) in generated_schemas() {
        let file = repo_root().join(&path);
        if write {
            std::fs::create_dir_all(file.parent().expect("a schema sits in a folder"))
                .expect("make schemas/");
            std::fs::write(&file, &fresh).expect("write the schema");
        }
        let committed = std::fs::read_to_string(&file).unwrap_or_default();
        assert!(
            committed == fresh,
            "{path} is stale; run FORGE_WRITE_SCHEMAS=1 cargo test -p repo-tests generated_schemas_are_current"
        );
    }
}

/// The check.sh groups a person can run, read from its case line; all is not a CI job of its own.
fn check_groups() -> Vec<String> {
    let script = std::fs::read_to_string(repo_root().join("check.sh")).expect("check.sh");
    let line = script
        .lines()
        .find(|l| l.trim_start().starts_with("rust |") && l.trim_end().ends_with(')'))
        .expect("check.sh's case line lists its groups");
    line.trim()
        .trim_end_matches(')')
        .split('|')
        .map(|g| g.trim().to_string())
        .filter(|g| g != "all")
        .collect()
}

#[test]
fn ci_runs_every_check_group() {
    let workflow = std::fs::read_to_string(repo_root().join(".github/workflows/checks.yml"))
        .expect("the CI workflow");
    let missing: Vec<String> = check_groups()
        .into_iter()
        .filter(|g| !workflow.contains(&format!("./check.sh {g}")))
        .collect();
    assert!(
        missing.is_empty(),
        "check.sh groups with no CI job: {missing:?}"
    );
}

#[test]
fn every_action_is_pinned_by_its_full_commit_hash() {
    let workflow = std::fs::read_to_string(repo_root().join(".github/workflows/checks.yml"))
        .expect("the CI workflow");
    for line in workflow
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let target = line
            .split("uses:")
            .nth(1)
            .unwrap_or_default()
            .split('#')
            .next()
            .unwrap_or_default()
            .trim();
        let pin = target.rsplit_once('@').map(|(_, p)| p).unwrap_or_default();
        assert!(
            pin.len() == 40 && pin.chars().all(|c| c.is_ascii_hexdigit()),
            "{target} is not pinned by a full commit hash"
        );
    }
}

#[test]
fn the_skill_names_both_job_tools() {
    let skill = std::fs::read_to_string(repo_root().join("skill/SKILL.md")).unwrap_or_default();
    for word in [
        "next_job",
        "submit_job",
        "`job`",
        "`wait`",
        "`done`",
        "`accepted`",
        "`refused`",
        "`stale`",
        "start_package",
        "helper_message",
        "continue_helper",
        "followup_task",
        "wait_agent",
    ] {
        assert!(skill.contains(word), "skill/SKILL.md never names {word}");
    }
}

#[test]
fn the_desk_hook_runs_the_stop_check() {
    let text = std::fs::read_to_string(repo_root().join("skill/hooks.json")).unwrap_or_default();
    let hooks: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    assert_eq!(
        hooks["hooks"]["Stop"][0]["hooks"][0]["command"], "forge stop-check",
        "skill/hooks.json runs forge stop-check on Stop"
    );
}

#[test]
fn a_judging_check_has_a_current_record_that_beats_sol() {
    let current = checks::implementation_hashes();
    let records = checks::records();
    for name in current.keys() {
        let count = records.iter().filter(|r| r.check == *name).count();
        assert_eq!(
            count, 1,
            "crates/checks/modes.json needs one record for {name}"
        );
    }
    for record in &records {
        let hash = current
            .get(&record.check)
            .unwrap_or_else(|| panic!("modes.json names no check called {}", record.check));
        if record.mode == checks::Mode::Judging {
            assert!(
                record.beats_sol(hash),
                "{} judges without a current record that beats Sol: calibrate it again or set it to shadow",
                record.check
            );
        }
    }
}

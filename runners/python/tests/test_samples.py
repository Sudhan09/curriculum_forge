import json
import subprocess
import sys
from pathlib import Path

RUNNER = Path(__file__).resolve().parent.parent / "samples.py"


def run(tmp_path: Path, sections: list[list[dict]]) -> list[dict]:
    plan = tmp_path / "samples.json"
    folders = [tmp_path / str(n) for n in range(len(sections))]
    for folder in folders:
        folder.mkdir(exist_ok=True)
    plan.write_text(json.dumps([{"folder": str(f), "pieces": p} for f, p in zip(folders, sections, strict=True)]))
    out = tmp_path / "samples.jsonl"
    subprocess.run([sys.executable, str(RUNNER), str(plan), str(out)], check=True, cwd=tmp_path, timeout=30)
    return [json.loads(line) for line in out.read_text().splitlines()]


def test_a_session_shows_each_statements_output(tmp_path: Path) -> None:
    session = {"kind": "session", "statements": ["x = 2", "x * 3", "for i in range(x):\n    print(i)\n", "None"]}
    [done] = run(tmp_path, [[session]])
    assert (done["section"], done["piece"]) == (0, 0)
    assert done["outputs"] == ["", "6\n", "0\n1\n", ""]


def test_a_section_shares_one_namespace_and_sections_do_not(tmp_path: Path) -> None:
    first = [{"kind": "script", "code": "total = 5\n"}, {"kind": "script", "code": "print(total + 1)\n"}]
    second = [{"kind": "script", "code": "print(total)\n"}]
    results = run(tmp_path, [first, second])
    assert results[1]["output"] == "6\n" and not results[1]["failed"]
    assert results[2]["failed"]
    assert results[2]["output"].endswith("NameError: name 'total' is not defined\n")


def test_an_error_in_a_session_shows_its_traceback_and_the_session_goes_on(tmp_path: Path) -> None:
    session = {"kind": "session", "statements": ["1 / 0", "print('after')"]}
    [done] = run(tmp_path, [[session]])
    assert done["outputs"][0].startswith("Traceback (most recent call last):\n")
    assert done["outputs"][0].endswith("ZeroDivisionError: division by zero\n")
    assert done["outputs"][1] == "after\n"


def test_each_result_is_written_as_soon_as_its_piece_ends(tmp_path: Path) -> None:
    pieces = [{"kind": "script", "code": "print('one')\n"}, {"kind": "script", "code": "import os\nos._exit(3)\n"}]
    plan = tmp_path / "samples.json"
    plan.write_text(json.dumps([{"folder": str(tmp_path), "pieces": pieces}]))
    out = tmp_path / "samples.jsonl"
    done = subprocess.run([sys.executable, str(RUNNER), str(plan), str(out)], check=False, cwd=tmp_path)
    assert done.returncode == 3
    assert [json.loads(line)["output"] for line in out.read_text().splitlines()] == ["one\n"]


def test_a_piece_that_prints_too_much_is_cut_and_fails(tmp_path: Path) -> None:
    loud = {"kind": "script", "code": "for _ in range(3):\n    print('y' * 600_000)\n"}
    session = {"kind": "session", "statements": ["print('z' * 700_000)", "print('z' * 700_000)"]}
    script, said = run(tmp_path, [[loud, session]])
    assert script["cut"] and script["failed"]
    assert len(script["output"]) == 1024 * 1024
    assert said["cut"], "a session's statements share one limit"
    assert sum(len(o) for o in said["outputs"]) == 1024 * 1024


def test_each_section_runs_in_its_own_folder(tmp_path: Path) -> None:
    first = [{"kind": "script", "code": "open('made.txt', 'w').write('x')\n"}]
    second = [{"kind": "script", "code": "import os\nprint(os.path.exists('made.txt'))\n"}]
    results = run(tmp_path, [first, second])
    assert results[1]["output"] == "False\n"
    assert (tmp_path / "0" / "made.txt").exists()


def test_the_output_limit_counts_bytes(tmp_path: Path) -> None:
    wide = {"kind": "script", "code": "print('\\U0001F600' * 300_000)\n"}
    [done] = run(tmp_path, [[wide]])
    assert done["cut"] and done["failed"]
    assert len(done["output"].encode()) <= 1024 * 1024


def test_a_surrogate_fails_the_print_as_in_a_terminal(tmp_path: Path) -> None:
    odd = {"kind": "script", "code": "print('before' + chr(0xD800) + 'after')\n"}
    [done] = run(tmp_path, [[odd]])
    assert done["failed"]
    assert "UnicodeEncodeError" in done["output"]


def test_nothing_is_kept_after_the_cut(tmp_path: Path) -> None:
    code = "import sys\nsys.stdout.write('y' * (1024 * 1024 - 1))\nsys.stdout.write('\u00e9')\nsys.stdout.write('Z')\n"
    [done] = run(tmp_path, [[{"kind": "script", "code": code}]])
    assert done["cut"]
    assert done["output"] == "y" * (1024 * 1024 - 1), "the kept output is what the run began to print"

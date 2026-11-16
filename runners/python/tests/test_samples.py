import json
import subprocess
import sys
from pathlib import Path

RUNNER = Path(__file__).resolve().parent.parent / "samples.py"


def run(tmp_path: Path, sections: list[list[dict]]) -> list[dict]:
    plan = tmp_path / "samples.json"
    plan.write_text(json.dumps(sections))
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
    plan.write_text(json.dumps([pieces]))
    out = tmp_path / "samples.jsonl"
    done = subprocess.run([sys.executable, str(RUNNER), str(plan), str(out)], check=False, cwd=tmp_path)
    assert done.returncode == 3
    assert [json.loads(line)["output"] for line in out.read_text().splitlines()] == ["one\n"]

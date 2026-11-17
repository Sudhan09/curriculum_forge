import hashlib
import json
import resource
import subprocess
import sys
from pathlib import Path

RECORDER = Path(__file__).resolve().parent.parent / "recorder.py"


def record(tmp_path: Path, source: str, *extra: str, files: dict[str, str] | None = None) -> tuple[int, list[dict]]:
    script = tmp_path / "lesson.py"
    script.write_text(source)
    for name, text in (files or {}).items():
        (tmp_path / name).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / name).write_text(text)
    out = tmp_path / "run.jsonl"
    command = [sys.executable, str(RECORDER), "--out", str(out), *extra, str(script)]
    done = subprocess.run(command, check=False, capture_output=True, cwd=tmp_path)
    return done.returncode, [json.loads(line) for line in out.read_text().splitlines()]


def test_records_call_line_and_return(tmp_path: Path) -> None:
    code, events = record(tmp_path, "def double(x):\n    return x * 2\n\nprint(double(3))\n")
    assert code == 0
    kinds = [(e["event"], e["function"]) for e in events]
    assert ("call", "double") in kinds
    assert ("line", "double") in kinds
    assert ("return", "double") in kinds


def test_a_return_step_carries_the_returned_value(tmp_path: Path) -> None:
    code, events = record(
        tmp_path, "def double(x):\n    return x * 2\n\ndef nothing():\n    pass\n\ndouble(3)\nnothing()\n"
    )
    assert code == 0
    returns = {e["function"]: e for e in events if e["event"] == "return"}
    assert returns["double"]["returned"] == 6
    assert returns["nothing"]["returned"] is None
    assert all("returned" not in e for e in events if e["event"] != "return")


def test_records_an_exception_and_a_failing_exit(tmp_path: Path) -> None:
    code, events = record(tmp_path, "def boom():\n    raise ValueError('no')\n\nboom()\n")
    assert code == 1
    raised = [e for e in events if e["event"] == "exception" and e["function"] == "boom"]
    assert raised[0]["line"] == 2
    assert raised[0]["exception"] == "ValueError"


def test_sys_exit_with_no_code_is_a_clean_exit(tmp_path: Path) -> None:
    code, _ = record(tmp_path, "import sys\nprint('done')\nsys.exit()\n")
    assert code == 0
    code, _ = record(tmp_path, "import sys\nsys.exit('bad input')\n")
    assert code == 1


def test_records_async_task_waits_and_resumes(tmp_path: Path) -> None:
    source = (
        "import asyncio\n\n"
        "async def worker(n):\n"
        "    await asyncio.sleep(0.01 * n)\n"
        "    return n\n\n"
        "async def main():\n"
        "    a = asyncio.create_task(worker(1), name='a')\n"
        "    b = asyncio.create_task(worker(2), name='b')\n"
        "    print(await a + await b)\n\n"
        "asyncio.run(main())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    lane = [e for e in events if e["event"].startswith("task_") and e.get("task") == "a"]
    assert [e["event"] for e in lane] == ["task_start", "task_wait", "task_resume", "task_end"]
    assert all(e["function"] == "worker" for e in lane)
    times = [e["time"] for e in lane]
    assert times == sorted(times)
    assert times[2] - times[1] >= 0.005, "the resume comes after the sleep"


def test_a_cancelled_task_ends_with_its_cancellation(tmp_path: Path) -> None:
    source = (
        "import asyncio\n\n"
        "async def worker():\n"
        "    await asyncio.sleep(10)\n\n"
        "async def main():\n"
        "    t = asyncio.create_task(worker(), name='w')\n"
        "    await asyncio.sleep(0)\n"
        "    t.cancel()\n"
        "    try:\n"
        "        await t\n"
        "    except asyncio.CancelledError:\n"
        "        print('cancelled')\n\n"
        "asyncio.run(main())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    ends = [e for e in events if e["event"] == "task_end" and e.get("task") == "w"]
    assert ends[-1]["exception"] == "CancelledError"
    clean = [e for e in events if e["event"] == "task_end" and e["function"] == "main"]
    assert all("exception" not in e for e in clean)


def test_records_local_values_as_json_safe_data(tmp_path: Path) -> None:
    source = (
        "import math\n\n"
        "class Box:\n"
        "    pass\n\n"
        "class Grid:\n"
        "    def tolist(self):\n"
        "        return [[1, 2], [3, 4]]\n\n"
        "def look():\n"
        "    items = (1, 2)\n"
        "    seen = {3, 1, 2}\n"
        "    table = {1: 'one'}\n"
        "    clash = {1: 'int', '1': 'text'}\n"
        "    many = set(range(300))\n"
        "    alike = {'x' * 250 + str(n) for n in range(300)}\n"
        "    odd = float('nan')\n"
        "    box = Box()\n"
        "    grid = Grid()\n"
        "    return items\n\n"
        "size = 3\n"
        "look()\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    last = [e for e in events if e["event"] == "return" and e["function"] == "look"][-1]["values"]
    assert last["items"] == [1, 2]
    assert last["seen"] == [1, 2, 3]
    assert last["table"] == {"1": "one"}
    assert last["clash"] == {"1": "int", "1#2": "text"}, "keys that read alike both stay"
    assert last["many"] == sorted(range(300), key=str)[:200], "a big set keeps its smallest items, whatever their order"
    alike = sorted(
        ("x" * 250 + str(n) for n in range(300)),
        key=lambda s: (repr(s)[:200], hashlib.sha256(repr(s).encode()).hexdigest()),
    )[:200]
    assert last["alike"] == alike, "items alike in their first 200 characters still sort by all of their text"
    assert last["odd"] == "nan"
    assert "0x" not in last["box"] and "Box" in last["box"]
    assert last["grid"] == [[1, 2], [3, 4]]
    module = [e for e in events if e["function"] == "<module>" and e.get("values")][-1]["values"]
    assert module["size"] == 3
    assert "math" not in module and "look" not in module and "Box" not in module


def test_records_the_code_folders_own_modules_with_their_file(tmp_path: Path) -> None:
    files = {"src/tools/maths.py": "def triple(x):\n    return x * 3\n", "src/tools/__init__.py": ""}
    code, events = record(tmp_path, "from tools.maths import triple\n\nprint(triple(2))\n", files=files)
    assert code == 0
    assert any(e["file"] == "src/tools/maths.py" and e["function"] == "triple" for e in events)
    assert all(e["file"].endswith(".py") and not e["file"].startswith("..") for e in events)


def test_stops_writing_at_its_size_limit(tmp_path: Path) -> None:
    code, events = record(
        tmp_path, "total = 0\nfor i in range(10000):\n    total += i\nprint(total)\n", "--limit-bytes", "4000"
    )
    assert code == 0, "the script still runs to its end"
    assert (tmp_path / "run.jsonl").stat().st_size <= 4000
    assert (tmp_path / "run.jsonl.truncated").exists()
    assert events, "it kept what fit"


def test_a_big_set_of_large_items_stays_within_the_labs_memory(tmp_path: Path) -> None:
    source = (
        "def look():\n"
        "    big = b'x' * 3 * 1024 * 1024\n"
        "    items = {(big, n) for n in range(201)}\n"
        "    return len(items)\n\n"
        "print(look())\n"
    )
    code, _ = record(tmp_path, source)
    assert code == 0
    peak_kib = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    assert peak_kib < 200 * 1024, f"the recorder peaked at {peak_kib // 1024} MiB; the lab allows 512"


def test_an_await_suspends_and_resumes_the_same_call(tmp_path: Path) -> None:
    source = (
        "import asyncio\n\nasync def nap():\n    await asyncio.sleep(0)\n    return 5\n\nprint(asyncio.run(nap()))\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    nap = [e for e in events if e["function"] == "nap" and not e["event"].startswith("task_")]
    kinds = [e["event"] for e in nap if e["event"] != "line"]
    assert kinds == ["call", "suspend", "resume", "return"]
    assert len({e["call"] for e in nap}) == 1, "the resumed call keeps its number"
    assert nap[-1]["returned"] == 5
    assert all(e["task"] == "Task-1" and e["task_id"] == 1 for e in nap)
    assert all(isinstance(e["time"], float) for e in events)


def test_a_frame_left_by_an_exception_unwinds_even_through_a_finally(tmp_path: Path) -> None:
    source = (
        "class A:\n"
        "    def f(self):\n"
        "        try:\n"
        "            raise ValueError('no')\n"
        "        finally:\n"
        "            done = True\n\n"
        "class B:\n"
        "    def f(self):\n"
        "        return 2\n\n"
        "try:\n"
        "    A().f()\n"
        "except ValueError:\n"
        "    print(B().f())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    ends = [(e["function"], e["event"], e.get("exception")) for e in events if e["event"] in ("return", "unwind")]
    assert ("A.f", "unwind", "ValueError") in ends
    assert ("B.f", "return", None) in ends
    calls = {e["function"]: e["call"] for e in events if e["event"] == "call"}
    assert calls["A.f"] != calls["B.f"]


def test_tasks_with_one_name_keep_their_own_numbers(tmp_path: Path) -> None:
    source = (
        "import asyncio\n\n"
        "async def worker():\n"
        "    await asyncio.sleep(0)\n\n"
        "async def main():\n"
        "    await asyncio.gather(*(asyncio.create_task(worker(), name='w') for _ in range(2)))\n\n"
        "asyncio.run(main())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    starts = [e for e in events if e["event"] == "task_start" and e["function"] == "worker"]
    assert [e["task"] for e in starts] == ["w", "w"]
    assert len({e["task_id"] for e in starts}) == 2
    assert not any(e["event"] == "exception" for e in events), "an await's own StopIteration isn't the lesson's"


def test_the_exception_that_leaves_a_frame_is_the_one_named(tmp_path: Path) -> None:
    source = (
        "def f():\n"
        "    try:\n"
        "        raise ValueError('v')\n"
        "    finally:\n"
        "        try:\n"
        "            raise KeyError('k')\n"
        "        except KeyError:\n"
        "            pass\n\n"
        "try:\n"
        "    f()\n"
        "except ValueError:\n"
        "    pass\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    assert [e["exception"] for e in events if e["event"] == "unwind"] == ["ValueError"]


def test_a_cancelled_worker_that_catches_it_resumes_and_runs(tmp_path: Path) -> None:
    source = (
        "import asyncio\n\n"
        "async def worker():\n"
        "    try:\n"
        "        await asyncio.sleep(10)\n"
        "    except asyncio.CancelledError:\n"
        "        return 'caught'\n\n"
        "async def main():\n"
        "    t = asyncio.create_task(worker(), name='w')\n"
        "    await asyncio.sleep(0)\n"
        "    t.cancel()\n"
        "    print(await t)\n\n"
        "asyncio.run(main())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    lane = [e["event"] for e in events if e["event"].startswith("task_") and e.get("task") == "w"]
    assert lane == ["task_start", "task_wait", "task_resume", "task_end"]


def test_an_explicit_stop_iteration_and_two_lambdas_are_kept_apart(tmp_path: Path) -> None:
    source = (
        "import asyncio\n\n"
        "async def explicit():\n"
        "    try:\n"
        "        raise StopIteration\n"
        "    except StopIteration:\n"
        "        return 1\n\n"
        "double = lambda x: x * 2\n"
        "triple = lambda x: x * 3\n"
        "half, third = lambda x: x / 2, lambda x: x / 3\n"
        "print(asyncio.run(explicit()), double(1), triple(1), half(1), third(1))\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    assert any(e["event"] == "exception" and e["exception"] == "StopIteration" for e in events)
    lambdas = {e["function"] for e in events if e["event"] == "call" and "lambda" in e["function"]}
    assert len(lambdas) == 4, lambdas
    assert {name.split(":")[0] for name in lambdas} == {"<lambda>@9", "<lambda>@10", "<lambda>@11"}


def test_an_awaited_stop_async_iteration_is_kept_and_an_async_fors_end_is_not(tmp_path: Path) -> None:
    source = (
        "import asyncio\n\n"
        "async def items():\n"
        "    yield 1\n\n"
        "async def main():\n"
        "    async for _ in items():\n"
        "        pass\n"
        "    done = asyncio.get_running_loop().create_future()\n"
        "    done.set_exception(StopAsyncIteration())\n"
        "    try:\n"
        "        await done\n"
        "    except StopAsyncIteration:\n"
        "        pass\n\n"
        "asyncio.run(main())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    raised = [e["line"] for e in events if e["event"] == "exception" and e["function"] == "main"]
    assert raised == [12]


def test_a_whole_number_the_page_cant_hold_exactly_is_kept_as_text(tmp_path: Path) -> None:
    source = "def look():\n    big = 2**64\n    edge = 2**53 - 1\n    past = -(2**53)\n    return big\n\nlook()\n"
    code, events = record(tmp_path, source)
    assert code == 0
    last = [e for e in events if e["event"] == "return" and e["function"] == "look"][-1]
    assert last["values"] == {"big": "18446744073709551616", "edge": 2**53 - 1, "past": "-9007199254740992"}
    assert last["returned"] == "18446744073709551616"


def test_a_long_number_in_ordinary_text_is_kept(tmp_path: Path) -> None:
    source = (
        "from pathlib import PurePosixPath\n\n"
        "def show(label):\n"
        "    return 1\n\n"
        "show(PurePosixPath('run 123456789:result'))\n"
        "show(PurePosixPath('runs/<sample 123456789:result>'))\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    shown = [e["values"]["label"] for e in events if e["function"] == "show" and "label" in e.get("values", {})]
    assert set(shown) == {
        "PurePosixPath('run 123456789:result')",
        "PurePosixPath('runs/<sample 123456789:result>')",
    }


def test_a_number_that_isnt_the_objects_id_is_kept(tmp_path: Path) -> None:
    source = (
        "class Batch:\n"
        "    def __repr__(self):\n"
        "        return '<Batch 123456789:ready>'\n\n"
        "def show(batch):\n"
        "    return 1\n\n"
        "show(Batch())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    shown = [e["values"]["batch"] for e in events if e["function"] == "show" and "batch" in e.get("values", {})]
    assert set(shown) == {"<Batch 123456789:ready>"}


def test_a_script_in_a_subfolder_records_from_the_root(tmp_path: Path) -> None:
    (tmp_path / "src" / "tool").mkdir(parents=True)
    (tmp_path / "src" / "tool" / "__init__.py").write_text("def double(x):\n    return x * 2\n")
    (tmp_path / "drills").mkdir()
    drill = tmp_path / "drills" / "bug1.py"
    drill.write_text("from tool import double\n\nprint(double(3))\n")
    out = tmp_path / "run.jsonl"
    command = [sys.executable, str(RECORDER), "--out", str(out), "--root", str(tmp_path), str(drill)]
    done = subprocess.run(command, check=False, capture_output=True, cwd=tmp_path)
    assert done.returncode == 0, done.stderr
    events = [json.loads(line) for line in out.read_text().splitlines()]
    assert ("call", "double") in [(e["event"], e["function"]) for e in events]


def test_an_object_id_in_a_repr_is_left_out(tmp_path: Path) -> None:
    source = (
        "class State:\n"
        "    def __repr__(self):\n"
        "        return f'<State {id(self)}: attempt #1>'\n\n"
        "def show(state):\n"
        "    return 1\n\n"
        "show(State())\n"
    )
    code, events = record(tmp_path, source)
    assert code == 0
    shown = [e["values"]["state"] for e in events if e["function"] == "show" and "state" in e.get("values", {})]
    assert shown
    assert set(shown) == {"<State: attempt #1>"}

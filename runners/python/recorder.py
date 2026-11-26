"""Runs one Python script and records each step of its code folder's own files as JSON lines."""

import argparse
import asyncio
import dis
import functools
import hashlib
import heapq
import inspect
import json
import math
import os
import re
import runpy
import sys
import time
import types
import weakref
from types import CodeType, FrameType
from typing import Any

ADDRESS = re.compile(r" at (?:0x[0-9a-fA-F]+|[0-9]{9,})")
OBJECT_ID = re.compile(r"(<[A-Za-z_][\w.]*) ([0-9]{9,})(?=[:>])")
LEFT_OUT = (types.ModuleType, types.FunctionType, types.BuiltinFunctionType, types.MethodType, type)
DEPTH = 4
ITEMS = 200
TEXT = 200
EXACT = 2**53 - 1
YIELDS = {dis.opmap[name] for name in ("YIELD_VALUE",) if name in dis.opmap}
RETURNS = {dis.opmap[name] for name in ("RETURN_VALUE", "RETURN_CONST") if name in dis.opmap}
RESUME = dis.opmap["RESUME"]
SENDS = {dis.opmap[name] for name in ("SEND", "END_SEND") if name in dis.opmap}


def whole_text(value: Any) -> str:
    """A value's repr without memory addresses, so the same run gives the same text."""
    try:
        shown = repr(value)
    except Exception:  # noqa: BLE001 - a broken repr still gets a name
        shown = f"<{type(value).__name__}>"
    shown = ADDRESS.sub("", shown)
    found = OBJECT_ID.match(shown)
    if found and int(found.group(2)) == id(value):
        shown = found.group(1) + shown[found.end() :]
    return shown


def text(value: Any) -> str:
    """A value's text as a step shows it, cut to TEXT characters."""
    return whole_text(value)[:TEXT]


def sort_key(value: Any) -> tuple[str, str]:
    """A short key that orders values by their whole text: its first TEXT characters, then a hash of all of it."""
    shown = whole_text(value)
    return shown[:TEXT], hashlib.sha256(shown.encode("utf-8", "surrogatepass")).hexdigest()


def safe(value: Any, depth: int = 0) -> Any:
    """A JSON-safe copy of a value: arrays, tuples and sets as lists, anything else as text."""
    if isinstance(value, int) and not isinstance(value, bool) and abs(value) > EXACT:
        return text(value)
    if value is None or isinstance(value, (bool, int, str)):
        return value
    if isinstance(value, float):
        return value if math.isfinite(value) else repr(value)
    if depth >= DEPTH:
        return text(value)
    if isinstance(value, dict):
        copy: dict[str, Any] = {}
        for k, v in list(value.items())[:ITEMS]:
            key = k if isinstance(k, str) else text(k)
            name, n = key, 2
            while name in copy:
                name, n = f"{key}#{n}", n + 1
            copy[name] = safe(v, depth + 1)
        return copy
    if isinstance(value, (list, tuple)):
        return [safe(v, depth + 1) for v in value[:ITEMS]]
    if isinstance(value, (set, frozenset)):
        return [safe(v, depth + 1) for v in heapq.nsmallest(ITEMS, value, key=sort_key)]
    tolist = getattr(value, "tolist", None)
    if callable(tolist):
        try:
            return safe(tolist(), depth + 1)
        except Exception:  # noqa: BLE001 - an array that can't list itself is shown as text
            return text(value)
    return text(value)


def name_of(code: CodeType) -> str:
    """A function's qualified name, with where its body starts when the name can't tell it apart, as for a lambda."""
    if code.co_name.startswith("<") and code.co_name != "<module>":
        column = next((c for n, (_, _, c, _) in enumerate(code.co_positions()) if n > 0 and c is not None), 0)
        return f"{code.co_qualname}@{code.co_firstlineno}:{column}"
    return code.co_qualname


@functools.cache
def anext_sends(code: CodeType) -> frozenset[int]:
    """The offsets where an async for awaits its next item, whose StopAsyncIteration only ends the loop."""
    steps = list(dis.get_instructions(code))
    return frozenset(
        step.offset
        for n, step in enumerate(steps)
        if step.opname == "SEND" and n >= 2 and steps[n - 2].opname == "GET_ANEXT"
    )


def machinery(code: CodeType, offset: int, error: type[BaseException]) -> bool:
    """Whether an exception at an await is the interpreter's own: a finished call's StopIteration, or an async for's end."""
    if error is StopIteration:
        return True
    return error is StopAsyncIteration and offset in anext_sends(code)


def local_values(frame: FrameType) -> dict[str, Any]:
    """The frame's own names and their values; modules, functions and classes are left out."""
    return {
        name: safe(value)
        for name, value in list(frame.f_locals.items())
        if not name.startswith("__") and not isinstance(value, LEFT_OUT)
    }


class Sink:
    """Writes steps as JSON lines until the size limit, then leaves a marker beside them and stops."""

    def __init__(self, path: str, limit: int) -> None:
        self.path = path
        self.limit = limit
        self.size = 0
        self.full = False
        self.out = open(path, "w", encoding="utf-8")  # noqa: SIM115 - closed in close()

    def write(self, step: dict[str, Any]) -> None:
        if self.full:
            return
        line = json.dumps(step, allow_nan=False) + "\n"
        if self.size + len(line.encode()) > self.limit:
            self.full = True
            with open(self.path + ".truncated", "w", encoding="utf-8") as marker:
                marker.write("truncated\n")
            return
        self.out.write(line)
        self.size += len(line.encode())

    def close(self) -> None:
        self.out.close()


class Recorder:
    """Sees the code folder's own frames: settrace for each step of a call, monitoring for tasks."""

    def __init__(self, folder: str, sink: Sink) -> None:
        self.folder = folder
        self.sink = sink
        self.started = time.monotonic()
        self.calls: dict[int, int] = {}
        self.next_call = 0
        self.raised: dict[int, str] = {}
        self.tasks: weakref.WeakKeyDictionary[asyncio.Task[Any], int] = weakref.WeakKeyDictionary()
        self.next_task = 0
        self.pending: tuple[int, dict[str, Any]] | None = None

    def flush(self) -> None:
        """Writes an unwind step still waiting for monitoring to name the exception that left its frame."""
        if self.pending is not None:
            self.sink.write(self.pending[1])
            self.pending = None

    def file_of(self, filename: str) -> str | None:
        if not os.path.isabs(filename):
            return None
        path = os.path.normpath(filename)
        return os.path.relpath(path, self.folder) if path.startswith(self.folder + os.sep) else None

    def clock(self) -> float:
        return round(time.monotonic() - self.started, 6)

    def task(self, step: dict[str, Any]) -> None:
        """Adds the running task's name and number to a step taken inside one."""
        try:
            task = asyncio.current_task()
        except RuntimeError:
            return
        if task is None:
            return
        if task not in self.tasks:
            self.next_task += 1
            self.tasks[task] = self.next_task
        step["task"] = task.get_name()
        step["task_id"] = self.tasks[task]

    def trace(self, frame: FrameType, event: str, arg: Any) -> Any:
        file = self.file_of(frame.f_code.co_filename)
        if file is None:
            return None
        self.flush()
        key = id(frame)
        code = frame.f_code.co_code
        at = frame.f_lasti
        op = code[at] if 0 <= at < len(code) else None
        if event == "exception" and op in SENDS and machinery(frame.f_code, at, arg[0]):
            return self.trace
        if event == "call":
            resumed = op == RESUME and at + 1 < len(code) and code[at + 1] & 3 != 0
            if resumed and key in self.calls:
                event = "resume"
            else:
                self.calls[key] = self.next_call = self.next_call + 1
        elif event == "return":
            event = "suspend" if op in YIELDS else "return" if op in RETURNS else "unwind"
        if key not in self.calls:
            self.calls[key] = self.next_call = self.next_call + 1
        step: dict[str, Any] = {
            "event": event,
            "file": file,
            "line": frame.f_lineno,
            "function": name_of(frame.f_code),
            "call": self.calls[key],
            "time": self.clock(),
        }
        if event == "exception":
            step["exception"] = self.raised[key] = arg[0].__name__
        if event == "return":
            step["returned"] = safe(arg)
        if event == "unwind":
            step["exception"] = self.raised.get(key, "an exception")
        self.task(step)
        values = local_values(frame)
        if values:
            step["values"] = values
        if event == "unwind":
            self.pending = (key, step)
        else:
            self.sink.write(step)
        if event in ("return", "unwind"):
            self.calls.pop(key, None)
            self.raised.pop(key, None)
        return self.trace

    def task_event(self, kind: str, local: bool) -> Any:
        def seen(code: CodeType, offset: int, *rest: Any) -> Any:
            thrown = rest[0] if rest and isinstance(rest[0], BaseException) else None
            leaving = self.pending is not None and self.pending[0] == id(sys._getframe(1))
            if kind == "task_end" and thrown is not None and self.pending is not None and leaving:
                self.pending[1]["exception"] = type(thrown).__name__
            self.flush()
            file = self.file_of(code.co_filename)
            if file is None or not code.co_flags & inspect.CO_COROUTINE:
                return sys.monitoring.DISABLE if local else None
            line = next((n for start, end, n in code.co_lines() if start <= offset < end and n), code.co_firstlineno)
            step: dict[str, Any] = {"event": kind, "file": file, "line": line, "function": name_of(code)}
            self.task(step)
            if kind == "task_end" and thrown is not None:
                step["exception"] = type(thrown).__name__
            step["time"] = self.clock()
            self.sink.write(step)
            return None

        return seen

    def start(self) -> None:
        monitoring = sys.monitoring
        tool = monitoring.PROFILER_ID
        events = monitoring.events
        monitoring.use_tool_id(tool, "forge-recorder")
        kinds = [
            (events.PY_START, "task_start"),
            (events.PY_YIELD, "task_wait"),
            (events.PY_RESUME, "task_resume"),
            (events.PY_THROW, "task_resume"),
            (events.PY_RETURN, "task_end"),
            (events.PY_UNWIND, "task_end"),
        ]
        mask = 0
        for event, kind in kinds:
            local = event not in (events.PY_UNWIND, events.PY_THROW)
            monitoring.register_callback(tool, event, self.task_event(kind, local))
            mask |= event
        monitoring.set_events(tool, mask)
        sys.settrace(self.trace)

    def stop(self) -> None:
        sys.settrace(None)
        self.flush()
        sys.monitoring.set_events(sys.monitoring.PROFILER_ID, 0)
        sys.monitoring.free_tool_id(sys.monitoring.PROFILER_ID)


def main(argv: list[str]) -> int:
    """Records the script named in argv and returns its exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, help="where the JSON lines go")
    parser.add_argument("--limit-bytes", type=int, default=4 * 1024 * 1024, help="where recording stops")
    parser.add_argument("--root", help="the code folder whose own files are recorded; the script's folder by default")
    parser.add_argument("script")
    parser.add_argument("args", nargs=argparse.REMAINDER)
    options = parser.parse_args(argv)
    script = os.path.abspath(options.script)
    sys.argv = [script, *options.args]
    folder = os.path.dirname(script)
    root = os.path.abspath(options.root) if options.root else folder
    sys.path[0:0] = list(dict.fromkeys([folder, root, os.path.join(root, "src")]))
    sink = Sink(options.out, options.limit_bytes)
    recorder = Recorder(root, sink)
    code = 0
    recorder.start()
    try:
        runpy.run_path(script, run_name="__main__")
    except SystemExit as stop:
        code = 0 if stop.code is None else stop.code if isinstance(stop.code, int) else 1
    except BaseException:  # noqa: BLE001 - the script's own failure is recorded, then reported
        code = 1
    finally:
        recorder.stop()
        sink.close()
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

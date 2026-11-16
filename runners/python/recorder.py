"""Runs one Python script and records each step of its code folder's own files as JSON lines."""

import argparse
import asyncio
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
from types import CodeType, FrameType
from typing import Any

ADDRESS = re.compile(r" at (?:0x[0-9a-fA-F]+|[0-9]{9,})")
LEFT_OUT = (types.ModuleType, types.FunctionType, types.BuiltinFunctionType, types.MethodType, type)
DEPTH = 4
ITEMS = 200
TEXT = 200


def whole_text(value: Any) -> str:
    """A value's repr without memory addresses, so the same run gives the same text."""
    try:
        shown = repr(value)
    except Exception:  # noqa: BLE001 - a broken repr still gets a name
        shown = f"<{type(value).__name__}>"
    return ADDRESS.sub("", shown)


def text(value: Any) -> str:
    """A value's text as a step shows it, cut to TEXT characters."""
    return whole_text(value)[:TEXT]


def sort_key(value: Any) -> tuple[str, str]:
    """A short key that orders values by their whole text: its first TEXT characters, then a hash of all of it."""
    shown = whole_text(value)
    return shown[:TEXT], hashlib.sha256(shown.encode("utf-8", "surrogatepass")).hexdigest()


def safe(value: Any, depth: int = 0) -> Any:
    """A JSON-safe copy of a value: arrays, tuples and sets as lists, anything else as text."""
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
    """Sees the code folder's own frames: settrace for calls, lines, returns and exceptions; monitoring for tasks."""

    def __init__(self, folder: str, sink: Sink) -> None:
        self.folder = folder
        self.sink = sink
        self.started = time.monotonic()

    def file_of(self, filename: str) -> str | None:
        if not os.path.isabs(filename):
            return None
        path = os.path.normpath(filename)
        return os.path.relpath(path, self.folder) if path.startswith(self.folder + os.sep) else None

    def trace(self, frame: FrameType, event: str, arg: Any) -> Any:
        file = self.file_of(frame.f_code.co_filename)
        if file is None:
            return None
        step: dict[str, Any] = {"event": event, "file": file, "line": frame.f_lineno, "function": frame.f_code.co_name}
        if event == "exception":
            step["exception"] = arg[0].__name__
        if event == "return":
            step["returned"] = safe(arg)
        values = local_values(frame)
        if values:
            step["values"] = values
        self.sink.write(step)
        return self.trace

    def task_event(self, kind: str, local: bool) -> Any:
        def seen(code: CodeType, offset: int, *rest: Any) -> Any:
            file = self.file_of(code.co_filename)
            if file is None or not code.co_flags & inspect.CO_COROUTINE:
                return sys.monitoring.DISABLE if local else None
            line = next((n for start, end, n in code.co_lines() if start <= offset < end and n), code.co_firstlineno)
            step: dict[str, Any] = {"event": kind, "file": file, "line": line, "function": code.co_name}
            try:
                task = asyncio.current_task()
            except RuntimeError:
                task = None
            if task is not None:
                step["task"] = task.get_name()
            if not local and rest and isinstance(rest[0], BaseException):
                step["exception"] = type(rest[0]).__name__
            step["time"] = round(time.monotonic() - self.started, 6)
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
            (events.PY_RETURN, "task_end"),
            (events.PY_UNWIND, "task_end"),
        ]
        mask = 0
        for event, kind in kinds:
            monitoring.register_callback(tool, event, self.task_event(kind, event != events.PY_UNWIND))
            mask |= event
        monitoring.set_events(tool, mask)
        sys.settrace(self.trace)

    def stop(self) -> None:
        sys.settrace(None)
        sys.monitoring.set_events(sys.monitoring.PROFILER_ID, 0)
        sys.monitoring.free_tool_id(sys.monitoring.PROFILER_ID)


def main(argv: list[str]) -> int:
    """Records the script named in argv and returns its exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, help="where the JSON lines go")
    parser.add_argument("--limit-bytes", type=int, default=4 * 1024 * 1024, help="where recording stops")
    parser.add_argument("script")
    parser.add_argument("args", nargs=argparse.REMAINDER)
    options = parser.parse_args(argv)
    script = os.path.abspath(options.script)
    sys.argv = [script, *options.args]
    folder = os.path.dirname(script)
    sys.path[0:0] = [folder, os.path.join(folder, "src")]
    sink = Sink(options.out, options.limit_bytes)
    recorder = Recorder(folder, sink)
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

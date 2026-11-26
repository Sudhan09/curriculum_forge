import { describe, expect, it } from "vitest";
import { day } from "../src/colours";
import type { Step } from "../src/recording";
import { laneMarkup, timeLanes } from "../src/types/time-lanes";
import { run } from "./run";

const task = (event: Step["event"], name: string, time: number, exception?: string): Step => ({
  event,
  file: "main.py",
  function: "worker",
  line: 3,
  task: name,
  time,
  ...(exception === undefined ? {} : { exception }),
});

describe("time lanes", () => {
  it("time lanes draw a wait between start and resume", () => {
    const model = timeLanes(
      run([
        task("task_start", "a", 0),
        task("task_wait", "a", 0.1),
        { event: "line", file: "main.py", function: "worker", line: 9, task: "a" },
        task("task_resume", "a", 0.3),
        task("task_end", "a", 0.4),
      ]),
    );
    expect(model.lanes.map((l) => l.label)).toEqual(["a"]);
    expect(model.frames[3]?.lanes.get("task:a")?.segments).toEqual([
      { from: 0, to: 0.1, spell: "running" },
      { from: 0.1, to: 0.3, spell: "waiting" },
    ]);
    expect(model.frames[2]?.time).toBe(0.1);
    const markup = laneMarkup(model, 3, day);
    expect(markup).toContain('class="segment waiting"');
    expect(markup).not.toContain('class="end');
    expect(laneMarkup(model, 4, day)).toContain('class="end done"');
  });

  it("a cancelled task ends its lane as cancelled, and lanes overlap in time", () => {
    const model = timeLanes(
      run([
        task("task_start", "a", 0),
        task("task_start", "b", 0.05),
        task("task_wait", "a", 0.1),
        task("task_end", "b", 0.2),
        task("task_end", "a", 0.25, "CancelledError"),
      ]),
    );
    expect(model.lanes.map((l) => l.label)).toEqual(["a", "b"]);
    const last = model.frames[4]?.lanes;
    expect(last?.get("task:a")?.ended).toBe("cancelled");
    expect(last?.get("task:b")?.ended).toBe("done");
    expect(laneMarkup(model, 4, day)).toContain('class="end cancelled"');
  });

  it("a nested coroutine's end does not end its task's lane", () => {
    const model = timeLanes(
      run([
        task("task_start", "a", 0),
        task("task_start", "a", 0.1),
        task("task_end", "a", 0.2),
        task("task_end", "a", 0.3),
      ]),
    );
    expect(model.frames[2]?.lanes.get("task:a")?.ended).toBeUndefined();
    expect(model.frames[3]?.lanes.get("task:a")?.ended).toBe("done");
  });

  it("a caught cancellation in a nested coroutine leaves its task running", () => {
    const model = timeLanes(
      run([
        task("task_start", "a", 0),
        task("task_start", "a", 0.1),
        task("task_end", "a", 0.2, "CancelledError"),
        task("task_end", "a", 0.3),
      ]),
    );
    expect(model.frames[2]?.lanes.get("task:a")?.ended).toBeUndefined();
    expect(model.frames[3]?.lanes.get("task:a")?.ended).toBe("done");
  });

  it("code outside tasks runs on a main lane that waits while tasks run", () => {
    const outside = (time: number): Step => ({ event: "line", file: "main.py", function: "<module>", line: 1, time });
    const model = timeLanes(
      run([outside(0), outside(0.1), task("task_start", "a", 0.2), task("task_end", "a", 0.5), outside(0.6)]),
    );
    expect(model.lanes.map((l) => l.label)).toEqual(["main", "a"]);
    expect(model.frames[4]?.lanes.get("main")?.segments).toEqual([
      { from: 0, to: 0.2, spell: "running" },
      { from: 0.2, to: 0.6, spell: "waiting" },
    ]);
    const plain = timeLanes(run([outside(0), outside(0.3)]));
    expect(plain.lanes.map((l) => l.label)).toEqual(["main"]);
    expect(plain.frames[1]?.lanes.get("main")?.segments).toEqual([{ from: 0, to: 0.3, spell: "running" }]);
  });

  it("two tasks with one name get two lanes, told apart by number", () => {
    const numbered = (event: Step["event"], id: number, time: number): Step => ({
      ...task(event, "w", time),
      task_id: id,
    });
    const model = timeLanes(
      run([numbered("task_start", 2, 0), numbered("task_start", 3, 0.1), numbered("task_end", 2, 0.2)]),
    );
    expect(model.lanes.map((l) => l.label)).toEqual(["w #2", "w #3"]);
    expect(model.frames[2]?.lanes.get("task:2")?.ended).toBe("done");
    expect(model.frames[2]?.lanes.get("task:3")?.ended).toBeUndefined();
    const named = (id: number, name: string): Step => ({ ...task("task_start", name, 0), task_id: id });
    const crowded = timeLanes(run([named(2, "w"), named(3, "w"), named(4, "w #2")]));
    expect(crowded.lanes.map((l) => l.key)).toEqual(["task:2", "task:3", "task:4"]);
    expect(crowded.frames[2]?.lanes.size).toBe(3);
  });

  it("task names are escaped", () => {
    const model = timeLanes(run([task("task_start", "<b>", 0)]));
    const markup = laneMarkup(model, 0, day);
    expect(markup).not.toContain("<b>");
    expect(markup).toContain("&lt;b&gt;");
  });
});

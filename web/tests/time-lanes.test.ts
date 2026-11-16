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
        { event: "line", file: "main.py", function: "main", line: 9 },
        task("task_resume", "a", 0.3),
        task("task_end", "a", 0.4),
      ]),
    );
    expect(model.lanes).toEqual(["a"]);
    expect(model.frames[3]?.lanes.get("a")?.segments).toEqual([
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
    expect(model.lanes).toEqual(["a", "b"]);
    const last = model.frames[4]?.lanes;
    expect(last?.get("a")?.ended).toBe("cancelled");
    expect(last?.get("b")?.ended).toBe("done");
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
    expect(model.frames[2]?.lanes.get("a")?.ended).toBeUndefined();
    expect(model.frames[3]?.lanes.get("a")?.ended).toBe("done");
  });

  it("task names are escaped", () => {
    const model = timeLanes(run([task("task_start", "<b>", 0)]));
    const markup = laneMarkup(model, 0, day);
    expect(markup).not.toContain("<b>");
    expect(markup).toContain("&lt;b&gt;");
  });
});

import { describe, expect, it } from "vitest";
import { day } from "../src/colours";
import type { Step } from "../src/recording";
import { stateMarkup, stateModel } from "../src/types/state-map";
import { run } from "./run";

const at = (values: Record<string, unknown>): Step => ({ event: "line", function: "call", line: 7, values });

const breaker = run([
  at({ state: "closed", fails: 0 }),
  at({ state: "closed", fails: 3, ok: false }),
  at({ state: "open", cause: "too many failures", ok: false }),
  at({ state: "half_open", cause: "cooled down" }),
  at({ state: "closed", ok: true }),
]);

describe("state map", () => {
  it("state map highlights the transition the step took", () => {
    const map = stateModel(breaker, { state: "state", event: "cause", guard: "ok" });
    expect(map.states).toEqual(["closed", "open", "half_open"]);
    expect(map.frames[2]?.took).toEqual({ from: "closed", to: "open" });
    const markup = stateMarkup(map, 2, day);
    expect(markup.split('class="move took"').length - 1).toBe(1);
    expect(markup).toContain('class="state current"');
    expect(markup).toContain("event: too many failures");
    expect(markup).toContain("guard: false");
    expect(stateMarkup(map, 1, day)).not.toContain("move took");
  });

  it("only moves the run took are drawn, and a state no move leaves is an exit", () => {
    const map = stateModel(run([at({ state: "new" }), at({ state: "done" })]), { state: "state" });
    expect(map.moves).toEqual([{ from: "new", to: "done" }]);
    expect(stateMarkup(map, 1, day)).toContain('class="state current exit"');
  });

  it("a step before any recorded state says so, and state names are escaped", () => {
    const map = stateModel(run([at({ other: 1 }), at({ state: "<b>" })]), { state: "state" });
    expect(stateMarkup(map, 0, day)).toContain("no recorded state yet");
    const markup = stateMarkup(map, 1, day);
    expect(markup).not.toContain("<b>");
    expect(markup).toContain("&lt;b&gt;");
  });
});

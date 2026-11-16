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

  it("only one call's values move the state: an unrelated function or a later call can't", () => {
    const step = (fn: string, call: number, state: string): Step => ({
      event: "line",
      file: "main.py",
      function: fn,
      line: 1,
      call,
      values: { state },
    });
    const mixed = run([
      step("Breaker.run", 1, "closed"),
      step("helper", 2, "unrelated"),
      step("Breaker.run", 1, "closed"),
      step("Breaker.run", 3, "open"),
    ]);
    const map = stateModel(mixed, { state: "state" });
    expect(map.states).toEqual(["closed"]);
    expect(map.moves).toEqual([]);
    expect(stateModel(mixed, { state: "state", function: "helper" }).states).toEqual(["unrelated"]);
  });

  it("a guard that stops being yes or no is cleared, and inherited names are no values", () => {
    const map = stateModel(run([at({ state: "closed", ok: true }), at({ state: "open", ok: null })]), {
      state: "state",
      guard: "ok",
    });
    expect(map.frames[1]?.guard).toBeUndefined();
    expect(stateMarkup(map, 1, day)).not.toContain("guard: true");
    const inherited = stateModel(run([at({ other: 1 })]), { state: "constructor" });
    expect(inherited.states).toEqual([]);
  });
});

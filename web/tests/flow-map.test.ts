import { describe, expect, it } from "vitest";
import { day } from "../src/colours";
import type { Step } from "../src/recording";
import { END, flowMarkup, flowModel, START } from "../src/types/flow-map";
import { run } from "./run";

const steps: Step[] = [
  { event: "call", file: "main.py", function: "<module>", line: 1 },
  { event: "call", file: "main.py", function: "total", line: 3, values: { items: [1, 2] } },
  { event: "call", file: "src/maths.py", function: "double", line: 1, values: { n: 1 } },
  { event: "return", file: "src/maths.py", function: "double", line: 2, values: { n: 1 }, returned: 2 },
  { event: "call", file: "src/maths.py", function: "double", line: 1, values: { n: 2 } },
  { event: "return", file: "src/maths.py", function: "double", line: 2, values: { n: 2 }, returned: 4 },
  { event: "line", file: "main.py", function: "total", line: 5 },
  { event: "return", file: "main.py", function: "total", line: 5, returned: 6 },
  { event: "return", file: "main.py", function: "<module>", line: 9 },
];

const cards = (markup: string): number => markup.split('class="card"').length - 1;

describe("flow map", () => {
  it("flow map draws one card per function", () => {
    const map = flowModel(run(steps));
    expect(map.columns).toEqual([START, "main.py", "src/maths.py", END]);
    expect(map.cards.map((c) => c.name)).toEqual(["total", "double"]);
    for (let at = 0; at < steps.length; at++) {
      expect(cards(flowMarkup(map, at, day))).toBe(2 + 2);
    }
  });

  it("a call travels from its caller and the answer rides back", () => {
    const map = flowModel(run(steps));
    expect(map.frames[1]?.signal).toEqual({ from: START, to: "main.py:total", kind: "call" });
    expect(map.frames[2]?.signal).toEqual({ from: "main.py:total", to: "src/maths.py:double", kind: "call" });
    expect(map.frames[3]?.signal).toEqual({ from: "src/maths.py:double", to: "main.py:total", kind: "answer" });
    expect(map.frames[3]?.values.get("src/maths.py:double")).toBe("↩ 2");
    expect(map.frames[7]?.signal).toEqual({ from: "main.py:total", to: END, kind: "answer" });
    expect(map.frames[7]?.values.get("main.py:total")).toBe("↩ 6");
    expect(map.frames[6]?.signal).toBeUndefined();
    expect(flowMarkup(map, 3, day)).toContain(`class="signal answer"`);
  });

  it("a raise colours its card and rides back as an error, even through a finally", () => {
    const map = flowModel(
      run([
        { event: "call", file: "main.py", function: "boom", line: 1, values: {} },
        { event: "exception", file: "main.py", function: "boom", line: 2, exception: "ValueError" },
        { event: "line", file: "main.py", function: "boom", line: 4 },
        { event: "unwind", file: "main.py", function: "boom", line: 4, exception: "ValueError" },
      ]),
    );
    expect(map.frames[3]?.signal).toEqual({ from: "main.py:boom", to: END, kind: "error" });
    expect(map.frames[3]?.values.get("main.py:boom")).toBe("✕ ValueError");
    const markup = flowMarkup(map, 3, day);
    expect(markup).toContain(`stroke="${day.stop}"`);
  });

  it("a caught exception still ends in an answer", () => {
    const map = flowModel(
      run([
        { event: "call", file: "main.py", function: "safe", line: 1, values: {} },
        { event: "exception", file: "main.py", function: "safe", line: 3, exception: "KeyError" },
        { event: "return", file: "main.py", function: "safe", line: 5, returned: 0 },
      ]),
    );
    expect(map.frames[1]?.values.get("main.py:safe")).toBe("✕ KeyError raised");
    expect(map.frames[2]?.signal).toEqual({ from: "main.py:safe", to: END, kind: "answer" });
    expect(map.frames[2]?.errors.size).toBe(0);
  });

  it("an await pauses a call without a signal, and the resumed call answers once", () => {
    const map = flowModel(
      run([
        { event: "call", file: "main.py", function: "main", line: 1, call: 1 },
        { event: "call", file: "main.py", function: "nap", line: 4, call: 2 },
        { event: "suspend", file: "main.py", function: "nap", line: 5, call: 2 },
        { event: "suspend", file: "main.py", function: "main", line: 2, call: 1 },
        { event: "resume", file: "main.py", function: "main", line: 2, call: 1 },
        { event: "resume", file: "main.py", function: "nap", line: 5, call: 2 },
        { event: "return", file: "main.py", function: "nap", line: 6, call: 2, returned: 5 },
        { event: "return", file: "main.py", function: "main", line: 3, call: 1, returned: 5 },
      ]),
    );
    expect(map.frames.slice(2, 6).map((f) => f.signal)).toEqual([undefined, undefined, undefined, undefined]);
    expect(map.frames[6]?.signal).toEqual({ from: "main.py:nap", to: "main.py:main", kind: "answer" });
    expect(map.frames[7]?.signal).toEqual({ from: "main.py:main", to: END, kind: "answer" });
  });

  it("methods with one name on two classes get their own cards", () => {
    const map = flowModel(
      run([
        { event: "call", file: "main.py", function: "A.f", line: 2, call: 1 },
        { event: "return", file: "main.py", function: "A.f", line: 3, call: 1, returned: 1 },
        { event: "call", file: "main.py", function: "B.f", line: 6, call: 2 },
        { event: "return", file: "main.py", function: "B.f", line: 7, call: 2, returned: 2 },
      ]),
    );
    expect(map.cards.map((c) => c.name)).toEqual(["A.f", "B.f"]);
    expect(map.frames[3]?.values.get("main.py:A.f")).toBe("↩ 1");
  });

  it("recorded text is escaped", () => {
    const map = flowModel(
      run([{ event: "call", file: "a<b>.py", function: "f", line: 1, values: { s: "<script>alert(1)</script>" } }]),
    );
    const markup = flowMarkup(map, 0, day);
    expect(markup).not.toContain("<script>");
    expect(markup).toContain("a&lt;b&gt;.py");
  });

  it("each step's map depends only on its index, so back restores it exactly", () => {
    const map = flowModel(run(steps));
    const at4 = flowMarkup(map, 4, day);
    flowMarkup(map, 5, day);
    expect(flowMarkup(map, 4, day)).toBe(at4);
  });
});

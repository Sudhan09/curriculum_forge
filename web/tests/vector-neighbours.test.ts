import { describe, expect, it } from "vitest";
import { day } from "../src/colours";
import type { Step } from "../src/recording";
import { neighbourMarkup, neighbourModel } from "../src/types/vector-neighbours";
import { run } from "./run";

const at = (values: Record<string, unknown>): Step => ({ event: "line", function: "search", line: 4, values });
const roles = { vectors: "vectors", query: "q", distances: "dist", neighbours: "top", metric: "metric" };

describe("vector neighbours", () => {
  it("vector neighbours mark the nearest by the recorded metric", () => {
    const frames = neighbourModel(
      run([
        at({ vectors: { a: [0, 0], b: [3, 4], c: [1, 0] }, q: [0, 1], metric: "euclidean" }),
        at({ dist: { a: 1, b: 4.24, c: 1.41 } }),
        at({ top: ["a", "c"] }),
      ]),
      roles,
    );
    expect(frames[0]?.points.map((p) => p.distance)).toEqual([undefined, undefined, undefined]);
    expect(frames[1]?.points.find((p) => p.id === "c")?.distance).toBe(1.41);
    const markup = neighbourMarkup(frames, 2, day);
    expect(markup.split('class="point neighbour"').length - 1).toBe(2);
    expect(markup).toContain("metric: euclidean");
    expect(markup).toContain("2 numbers, drawn as recorded");
    expect(neighbourMarkup(frames, 0, day)).toContain("a: not recorded");
  });

  it("vectors with more than two numbers are labelled as a projection", () => {
    const frames = neighbourModel(run([at({ vectors: [[1, 2, 3]], q: [0, 0, 1] })]), roles);
    const markup = neighbourMarkup(frames, 0, day);
    expect(markup).toContain("projected: first 2 of 3 numbers");
    expect(markup).toContain("metric: not recorded");
  });

  it("nothing is drawn before the vectors and the query are recorded, and ids are escaped", () => {
    const empty = neighbourModel(run([at({ vectors: [[1, 2]] })]), roles);
    expect(neighbourMarkup(empty, 0, day)).toContain("no recorded vectors and query yet");
    const frames = neighbourModel(run([at({ vectors: { "<i>": [1, 2] }, q: [0, 0] })]), roles);
    expect(neighbourMarkup(frames, 0, day)).not.toContain("<i>");
  });

  it("vectors near the largest numbers still get finite places", () => {
    const frames = neighbourModel(run([at({ vectors: { a: [1e308, 0], b: [-1e308, 0] }, q: [0, 1e308] })]), roles);
    const markup = neighbourMarkup(frames, 0, day);
    expect(markup).not.toContain("NaN");
    expect(markup.split('class="point').length - 1).toBe(2);
  });
});

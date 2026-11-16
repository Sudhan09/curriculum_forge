import { describe, expect, it } from "vitest";
import { draw } from "../src/index";
import { run } from "./run";

const recordings = new Map([["r1", run([])]]);

describe("draw", () => {
  it("draw rejects an unknown type", () => {
    expect(() => draw({ type: "P99", recording: "r1" }, {} as HTMLElement, recordings)).toThrow(
      "Unknown visualization type: P99",
    );
  });

  it("draw rejects the names every object inherits", () => {
    for (const name of ["toString", "constructor", "__proto__", "hasOwnProperty"]) {
      expect(() => draw({ type: name, recording: "r1" }, {} as HTMLElement, recordings)).toThrow(
        `Unknown visualization type: ${name}`,
      );
    }
  });

  it("draw refuses an entry whose recording is missing", () => {
    expect(() => draw({ type: "P26", recording: "gone" }, {} as HTMLElement, recordings)).toThrow(
      "No recording gone for P26",
    );
  });
});

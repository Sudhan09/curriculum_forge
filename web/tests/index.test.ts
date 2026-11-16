import { describe, expect, it } from "vitest";
import { draw } from "../src/index";

describe("draw", () => {
  it("draw rejects an unknown type", () => {
    expect(() => draw("P99", {} as HTMLElement, {})).toThrow("Unknown visualization type: P99");
  });
});

import { describe, expect, it } from "vitest";
import { day } from "../src/colours";
import type { Step } from "../src/recording";
import { resourceMarkup, resourceModel } from "../src/types/resource-boxes";
import { run } from "./run";

const at = (values: Record<string, unknown>): Step => ({ event: "line", function: "acquire", line: 3, values });
const count = (markup: string, cls: string): number => markup.split(`class="${cls}"`).length - 1;

describe("resource boxes", () => {
  it("resource boxes move a permit from free to used", () => {
    const frames = resourceModel(run([at({ limit: 2, in_use: 0 }), at({ in_use: 1 }), at({ in_use: 0 })]), {
      capacity: "limit",
      used: "in_use",
    });
    expect(frames.map((f) => f.used)).toEqual([0, 1, 0]);
    expect(frames[1]?.event).toBe("reserve 1");
    expect(frames[2]?.event).toBe("release 1");
    const markup = resourceMarkup(frames, 1, day);
    expect(count(markup, "unit used")).toBe(1);
    expect(count(markup, "unit free")).toBe(1);
    expect(markup).toContain("used 1 of 2 · free 1");
  });

  it("a token bucket reads its free units and names a refill", () => {
    const frames = resourceModel(run([at({ tokens: 3 }), at({ tokens: 2 }), at({ tokens: 3 })]), {
      capacity: "3",
      free: "tokens",
    });
    expect(frames.map((f) => f.event)).toEqual([undefined, "take 1", "refill +1"]);
    expect(resourceMarkup(frames, 1, day)).toContain("used 1 of 3 · free 2");
    expect(resourceMarkup(frames, 1, day)).not.toContain("full");
  });

  it("a full box says work waits, and nothing is drawn before its values are recorded", () => {
    const frames = resourceModel(run([at({ other: 1 }), at({ limit: 1, in_use: 1 })]), {
      capacity: "limit",
      used: "in_use",
    });
    expect(resourceMarkup(frames, 0, day)).toContain("no recorded value yet");
    expect(resourceMarkup(frames, 1, day)).toContain("full: work waits");
  });

  it("a value that isn't a number is never read as one", () => {
    const frames = resourceModel(run([at({ limit: "2", in_use: "1" })]), { capacity: "limit", used: "in_use" });
    expect(frames[0]?.used).toBeUndefined();
  });

  it("a count that stops being a number is cleared, not kept", () => {
    const frames = resourceModel(run([at({ limit: 2, in_use: 1 }), at({ in_use: null })]), {
      capacity: "limit",
      used: "in_use",
    });
    expect(frames.map((f) => f.used)).toEqual([1, undefined]);
    expect(resourceMarkup(frames, 1, day)).toContain("no recorded value yet");
  });
});

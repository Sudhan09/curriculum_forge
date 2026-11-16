import { describe, expect, it } from "vitest";
import type { Step } from "../src/recording";
import { type Clock, Stepper } from "../src/stepper";
import { run } from "./run";

const steps: Step[] = [
  { event: "call", function: "main", line: 1, values: {} },
  { event: "call", function: "double", line: 4, values: { n: 3 } },
  { event: "return", function: "double", line: 5, values: { n: 3, result: 6 } },
  { event: "line", function: "main", line: 2, values: { x: 6 } },
];

/** A clock the test ticks by hand. */
function handClock(): { clock: Clock; tick: () => void; running: () => boolean } {
  let tick: (() => void) | undefined;
  return {
    clock: (_ms, next) => {
      tick = next;
      return () => {
        tick = undefined;
      };
    },
    tick: () => tick?.(),
    running: () => tick !== undefined,
  };
}

describe("stepper", () => {
  it("the stepper walks a recording in time order", () => {
    const stepper = new Stepper(run(steps));
    const seen: number[] = [stepper.at];
    stepper.onChange((at) => seen.push(at));
    while (stepper.next()) {}
    expect(seen).toEqual([0, 1, 2, 3]);
    expect(stepper.step?.line).toBe(2);
    expect(stepper.next()).toBe(false);
    expect(stepper.back()).toBe(true);
    expect(stepper.step).toBe(steps[2]);
    stepper.seek(-5);
    expect(stepper.at).toBe(0);
    expect(stepper.back()).toBe(false);
  });

  it("play advances one step a tick and stops at the end; pause stops it", () => {
    const hand = handClock();
    const stepper = new Stepper(run(steps), hand.clock);
    stepper.play();
    hand.tick();
    expect(stepper.at).toBe(1);
    stepper.pause();
    expect(hand.running()).toBe(false);
    stepper.play();
    for (let n = 0; n < 5; n++) {
      hand.tick();
    }
    expect(stepper.at).toBe(3);
    expect(stepper.playing).toBe(false);
  });

  it("listeners hear when play starts and when it stops by itself at the end", () => {
    const hand = handClock();
    const stepper = new Stepper(run(steps), hand.clock);
    const heard: boolean[] = [];
    stepper.onChange(() => heard.push(stepper.playing));
    stepper.play();
    for (let n = 0; n < 5; n++) {
      hand.tick();
    }
    expect(heard[0]).toBe(true);
    expect(heard.at(-1)).toBe(false);
  });

  it("marks the values that changed since the same function's last step", () => {
    const stepper = new Stepper(run(steps));
    stepper.seek(1);
    expect(stepper.changed()).toEqual(["n"]);
    stepper.next();
    expect(stepper.changed()).toEqual(["result"]);
    stepper.next();
    expect(stepper.changed()).toEqual(["x"]);
  });

  it("an empty run has no step and does not move", () => {
    const stepper = new Stepper(run([]));
    expect(stepper.step).toBeUndefined();
    expect(stepper.next()).toBe(false);
    expect(stepper.changed()).toEqual([]);
  });
});

"use strict";
var forgeVisualizations = (() => {
  var __defProp = Object.defineProperty;
  var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
  var __getOwnPropNames = Object.getOwnPropertyNames;
  var __hasOwnProp = Object.prototype.hasOwnProperty;
  var __export = (target, all) => {
    for (var name in all)
      __defProp(target, name, { get: all[name], enumerable: true });
  };
  var __copyProps = (to, from, except, desc) => {
    if (from && typeof from === "object" || typeof from === "function") {
      for (let key of __getOwnPropNames(from))
        if (!__hasOwnProp.call(to, key) && key !== except)
          __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
    }
    return to;
  };
  var __toCommonJS = (mod) => __copyProps(__defProp({}, "__esModule", { value: true }), mod);

  // src/index.ts
  var index_exports = {};
  __export(index_exports, {
    Stepper: () => Stepper,
    day: () => day,
    draw: () => draw,
    fonts: () => fonts,
    night: () => night,
    valueColour: () => valueColour
  });

  // src/stepper.ts
  var browserClock = (milliseconds, tick) => {
    const id = setInterval(tick, milliseconds);
    return () => clearInterval(id);
  };
  var STEP_MILLISECONDS = 700;
  var Stepper = class {
    steps;
    index = 0;
    stop;
    clock;
    listeners = [];
    constructor(run, clock = browserClock) {
      this.steps = run.steps;
      this.clock = clock;
    }
    /** The index of the step shown now. */
    get at() {
      return this.index;
    }
    /** The step shown now; undefined only for a run with no steps. */
    get step() {
      return this.steps[this.index];
    }
    get playing() {
      return this.stop !== void 0;
    }
    /** Calls the listener with the new index after every move. */
    onChange(listener) {
      this.listeners.push(listener);
    }
    /** Shows the step at this index, kept inside the run. */
    seek(index) {
      const last = Math.max(this.steps.length - 1, 0);
      const next = Math.min(Math.max(Math.trunc(index), 0), last);
      if (next !== this.index) {
        this.index = next;
        for (const listener of this.listeners) {
          listener(next);
        }
      }
    }
    /** Moves one step on; false at the last step. */
    next() {
      const before = this.index;
      this.seek(before + 1);
      return this.index !== before;
    }
    /** Moves one step back; false at the first step. */
    back() {
      const before = this.index;
      this.seek(before - 1);
      return this.index !== before;
    }
    /** Moves one step each tick and stops by itself at the last step. */
    play() {
      if (this.stop !== void 0) {
        return;
      }
      this.stop = this.clock(STEP_MILLISECONDS, () => {
        if (!this.next()) {
          this.pause();
        }
      });
    }
    pause() {
      this.stop?.();
      this.stop = void 0;
    }
    /** The values at this step that differ from the last step of the same function, or are new there. */
    changed() {
      const step = this.step;
      if (step === void 0) {
        return [];
      }
      const earlier = this.steps.slice(0, this.index).reverse().find((s) => s.function === step.function);
      return Object.entries(step.values ?? {}).filter(([name, value]) => JSON.stringify(earlier?.values?.[name]) !== JSON.stringify(value)).map(([name]) => name);
    }
  };

  // src/colours.ts
  var day = {
    bg: "#c3d7e5",
    hi: "#e6f0f6",
    surface: "#d0e0eb",
    ink: "#141414",
    muted: "#445063",
    accent: "#0f5257",
    accentInk: "#ffffff",
    lamp: "#ffab3d",
    stop: "#a3341c"
  };
  var night = {
    bg: "#0f1922",
    hi: "#1d2f3f",
    surface: "#172430",
    ink: "#e8eef3",
    muted: "#93a3b3",
    accent: "#72d2c8",
    accentInk: "#06211f",
    lamp: "#8cc4ff",
    stop: "#ff8b6b"
  };
  var fonts = {
    text: '"Reddit Sans", system-ui, sans-serif',
    mono: '"JetBrains Mono", ui-monospace, monospace'
  };
  function valueColour(palette, changed) {
    return changed ? palette.accent : palette.muted;
  }

  // src/index.ts
  var types = /* @__PURE__ */ new Map();
  function draw(entry, container, recordings) {
    const run = recordings.get(entry.recording);
    if (run === void 0) {
      throw new Error(`No recording ${entry.recording} for ${entry.type}`);
    }
    const drawType = types.get(entry.type);
    if (drawType === void 0) {
      throw new Error(`Unknown visualization type: ${entry.type}`);
    }
    const stepper = new Stepper(run);
    drawType(container, run, stepper);
    return stepper;
  }
  return __toCommonJS(index_exports);
})();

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
    themePalette: () => themePalette,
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
  function themePalette() {
    const asked = globalThis.document?.documentElement?.dataset?.theme;
    if (asked === "dark" || asked === "light") {
      return asked === "dark" ? night : day;
    }
    return globalThis.matchMedia?.("(prefers-color-scheme: dark)").matches ? night : day;
  }

  // src/draw.ts
  function escapeMarkup(text2) {
    return text2.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;").replaceAll("'", "&#39;");
  }
  function shown(value, most = 36) {
    const text2 = value === void 0 ? "None" : JSON.stringify(value) ?? String(value);
    return text2.length > most ? `${text2.slice(0, most - 1)}\u2026` : text2;
  }

  // src/types/flow-map.ts
  var START = "START";
  var END = "END";
  function argumentsOf(values) {
    return Object.entries(values ?? {}).map(([name, value]) => `${name}=${shown(value, 18)}`).join(", ");
  }
  function flowModel(run) {
    const files = [];
    const cards = /* @__PURE__ */ new Map();
    const values = /* @__PURE__ */ new Map();
    const errors = /* @__PURE__ */ new Set();
    const raising = /* @__PURE__ */ new Set();
    const stack = [];
    const frames = [];
    for (const step of run.steps) {
      let signal;
      const file = step.file ?? "?";
      const id = `${file}:${step.function}`;
      const own = step.function !== "<module>" && !step.event.startsWith("task_");
      if (own && step.event === "call") {
        if (!files.includes(file)) {
          files.push(file);
        }
        if (!cards.has(id)) {
          const column = files.indexOf(file) + 1;
          const row = [...cards.values()].filter((c) => c.column === column).length;
          cards.set(id, { id, file, name: step.function, column, row });
        }
        signal = { from: stack.at(-1) ?? START, to: id, kind: "call" };
        stack.push(id);
        values.set(id, `\u2192 ${argumentsOf(step.values)}`);
      } else if (own && step.event === "exception") {
        raising.add(id);
        errors.add(id);
        values.set(id, `\u2715 ${step.exception ?? "an exception"}`);
      } else if (own && step.event === "line") {
        raising.delete(id);
      } else if (own && step.event === "return" && stack.at(-1) === id) {
        stack.pop();
        const to = stack.at(-1) ?? END;
        if (raising.delete(id)) {
          signal = { from: id, to, kind: "error" };
        } else {
          signal = { from: id, to, kind: "answer" };
          values.set(id, `\u21A9 ${shown(step.returned)}`);
        }
      }
      frames.push({ signal, values: new Map(values), errors: new Set(errors) });
    }
    return { columns: [START, ...files, END], cards: [...cards.values()], frames };
  }
  var COLUMN = 210;
  var GAP = 40;
  var CARD = 64;
  var HEADER = 44;
  var PAD = 16;
  function boxOf(map, id) {
    if (id === START) {
      return { x: PAD, y: HEADER };
    }
    if (id === END) {
      return { x: PAD + (map.columns.length - 1) * (COLUMN + GAP), y: HEADER };
    }
    const card = map.cards.find((c) => c.id === id);
    return { x: PAD + (card?.column ?? 0) * (COLUMN + GAP), y: HEADER + (card?.row ?? 0) * (CARD + PAD) };
  }
  function text(x, y, fill, font, size, body) {
    return `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(font)}" font-size="${size}">${escapeMarkup(body)}</text>`;
  }
  function box(id, title, under, underFill, at, edge, p) {
    return [
      `<g class="card" data-card="${escapeMarkup(id)}">`,
      `<rect x="${at.x}" y="${at.y}" width="${COLUMN}" height="${CARD}" rx="8" fill="${p.surface}" stroke="${edge}" stroke-width="2"/>`,
      text(at.x + 10, at.y + 22, p.ink, fonts.text, 15, title),
      text(at.x + 10, at.y + 50, underFill, fonts.mono, 12, under),
      "</g>"
    ].join("");
  }
  function flowMarkup(map, at, p) {
    const frame = map.frames[at];
    const before = at > 0 ? map.frames[at - 1] : void 0;
    const width = PAD * 2 + map.columns.length * COLUMN + (map.columns.length - 1) * GAP;
    const rows = Math.max(1, ...map.cards.map((c) => c.row + 1));
    const height = HEADER + rows * (CARD + PAD) + PAD;
    const signal = frame?.signal;
    const parts = [
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Flow map">`,
      `<rect width="${width}" height="${height}" fill="${p.bg}"/>`
    ];
    map.columns.forEach((name, n) => {
      parts.push(text(PAD + n * (COLUMN + GAP), 26, p.muted, fonts.mono, 13, name));
    });
    const ends = signal?.kind === "call" ? signal.from : signal?.to;
    parts.push(box(START, START, "you call", p.muted, boxOf(map, START), ends === START ? p.accent : p.muted, p));
    parts.push(box(END, END, "what came back", p.muted, boxOf(map, END), ends === END ? p.accent : p.muted, p));
    for (const card of map.cards) {
      const value = frame?.values.get(card.id) ?? "";
      const changed = value !== (before?.values.get(card.id) ?? "");
      const active = signal !== void 0 && (signal.from === card.id || signal.to === card.id);
      const edge = frame?.errors.has(card.id) ? p.stop : active ? p.accent : p.muted;
      parts.push(box(card.id, card.name, value, valueColour(p, changed), boxOf(map, card.id), edge, p));
    }
    if (signal !== void 0) {
      const from = boxOf(map, signal.from);
      const to = boxOf(map, signal.to);
      const colour = signal.kind === "error" ? p.stop : signal.kind === "answer" ? p.lamp : p.accent;
      const fromX = from.x + (to.x >= from.x ? COLUMN : 0);
      const toX = to.x + (to.x >= from.x ? 0 : COLUMN);
      parts.push(
        `<line class="signal ${signal.kind}" x1="${fromX}" y1="${from.y + CARD / 2}" x2="${toX}" y2="${to.y + CARD / 2}" stroke="${colour}" stroke-width="3"/>`
      );
    }
    parts.push("</svg>");
    return parts.join("");
  }
  var flowMap = (container, run, stepper) => {
    const map = flowModel(run);
    const show = () => {
      container.innerHTML = flowMarkup(map, stepper.at, themePalette());
    };
    stepper.onChange(show);
    show();
  };

  // src/types/resource-boxes.ts
  function resourceModel(run, values) {
    const names = [values.capacity, values.used, values.free].filter((n) => n !== void 0);
    const latest = /* @__PURE__ */ new Map();
    const fixed = Number(values.capacity);
    const frames = [];
    let before = { capacity: void 0, used: void 0, event: void 0 };
    for (const step of run.steps) {
      for (const [name, value] of Object.entries(step.values ?? {})) {
        if (names.includes(name) && typeof value === "number") {
          latest.set(name, value);
        }
      }
      const capacity = Number.isFinite(fixed) ? fixed : latest.get(values.capacity);
      const free = values.free === void 0 ? void 0 : latest.get(values.free);
      let used = values.used === void 0 ? void 0 : latest.get(values.used);
      if (used === void 0 && free !== void 0 && capacity !== void 0) {
        used = capacity - free;
      }
      let event;
      if (used !== void 0 && before.used !== void 0 && used !== before.used) {
        const moved = Math.abs(used - before.used);
        if (values.used === void 0) {
          event = used > before.used ? `take ${moved}` : `refill +${moved}`;
        } else {
          event = used > before.used ? `reserve ${moved}` : `release ${moved}`;
        }
      }
      const frame = { capacity, used, event };
      frames.push(frame);
      before = frame;
    }
    return frames;
  }
  var UNIT = 34;
  var GAP2 = 8;
  var PAD2 = 16;
  var MOST_BOXES = 40;
  function label(x, y, fill, size, body) {
    return `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(fonts.mono)}" font-size="${size}">${escapeMarkup(body)}</text>`;
  }
  function resourceMarkup(frames, at, p) {
    const frame = frames[at];
    const most = Math.max(1, ...frames.map((f) => f.capacity ?? 0));
    const boxes = most <= MOST_BOXES;
    const width = PAD2 * 2 + (boxes ? most * (UNIT + GAP2) : 480);
    const height = PAD2 * 2 + UNIT + 56;
    const parts = [
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Resource boxes">`,
      `<rect width="${width}" height="${height}" fill="${p.bg}"/>`
    ];
    if (frame?.capacity === void 0 || frame.used === void 0) {
      parts.push(label(PAD2, PAD2 + 20, p.muted, 13, "no recorded value yet"), "</svg>");
      return parts.join("");
    }
    const { capacity, used } = frame;
    if (boxes) {
      for (let n = 0; n < capacity; n++) {
        const taken = n < used;
        parts.push(
          `<rect class="unit ${taken ? "used" : "free"}" x="${PAD2 + n * (UNIT + GAP2)}" y="${PAD2}" width="${UNIT}" height="${UNIT}" rx="4" fill="${taken ? p.accent : p.surface}" stroke="${taken ? p.accent : p.muted}" stroke-width="2"/>`
        );
      }
    } else {
      const share = capacity > 0 ? Math.min(1, Math.max(0, used / capacity)) : 0;
      parts.push(
        `<rect class="bar free" x="${PAD2}" y="${PAD2}" width="480" height="${UNIT}" fill="${p.surface}" stroke="${p.muted}"/>`,
        `<rect class="bar used" x="${PAD2}" y="${PAD2}" width="${480 * share}" height="${UNIT}" fill="${p.accent}"/>`
      );
    }
    const full = used >= capacity ? " \xB7 full: work waits" : "";
    parts.push(label(PAD2, PAD2 + UNIT + 22, p.ink, 13, `used ${used} of ${capacity} \xB7 free ${capacity - used}${full}`));
    if (frame.event !== void 0) {
      parts.push(label(PAD2, PAD2 + UNIT + 44, p.accent, 13, frame.event));
    }
    parts.push("</svg>");
    return parts.join("");
  }
  var resourceBoxes = (container, run, stepper, entry) => {
    const frames = resourceModel(run, {
      capacity: entry.values?.capacity ?? "capacity",
      ...entry.values?.used === void 0 ? {} : { used: entry.values.used },
      ...entry.values?.free === void 0 ? {} : { free: entry.values.free }
    });
    const show = () => {
      container.innerHTML = resourceMarkup(frames, stepper.at, themePalette());
    };
    stepper.onChange(show);
    show();
  };

  // src/types/time-lanes.ts
  function laneOf(task) {
    return task ?? "main";
  }
  function copy(live, time) {
    const out = /* @__PURE__ */ new Map();
    for (const [name, lane] of live) {
      const open = lane.frame.ended === void 0 && time > lane.since;
      const segments = open ? [...lane.frame.segments, { from: lane.since, to: time, spell: lane.spell }] : [...lane.frame.segments];
      out.set(name, { segments, ended: lane.frame.ended });
    }
    return out;
  }
  function timeLanes(run) {
    const lanes = [];
    const live = /* @__PURE__ */ new Map();
    const frames = [];
    let time = 0;
    for (const step of run.steps) {
      time = Math.max(time, step.time ?? time);
      if (step.event.startsWith("task_")) {
        const name = laneOf(step.task);
        let lane = live.get(name);
        if (lane === void 0) {
          lanes.push(name);
          lane = { depth: 0, since: time, spell: "running", frame: { segments: [], ended: void 0 } };
          live.set(name, lane);
        }
        const close = (next) => {
          if (lane !== void 0 && time > lane.since) {
            lane.frame.segments.push({ from: lane.since, to: time, spell: lane.spell });
          }
          if (lane !== void 0) {
            lane.since = time;
            lane.spell = next;
          }
        };
        if (step.event === "task_start") {
          lane.depth += 1;
          lane.frame.ended = void 0;
        } else if (step.event === "task_wait") {
          close("waiting");
        } else if (step.event === "task_resume") {
          close("running");
        } else if (step.event === "task_end") {
          lane.depth = Math.max(0, lane.depth - 1);
          if (step.exception === "CancelledError") {
            close("running");
            lane.frame.ended = "cancelled";
          } else if (lane.depth === 0) {
            close("running");
            lane.frame.ended = step.exception ? "failed" : "done";
          }
        }
      }
      frames.push({ time, lanes: copy(live, time) });
    }
    return { lanes, last: time, frames };
  }
  var LABEL = 120;
  var ROW = 40;
  var TRACK = 640;
  var PAD3 = 16;
  function laneMarkup(model, at, p) {
    const frame = model.frames[at];
    const width = PAD3 * 2 + LABEL + TRACK;
    const height = PAD3 * 2 + Math.max(1, model.lanes.length) * ROW + 24;
    const scale = model.last > 0 ? TRACK / model.last : 0;
    const x = (time) => PAD3 + LABEL + time * scale;
    const parts = [
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Time lanes">`,
      `<rect width="${width}" height="${height}" fill="${p.bg}"/>`
    ];
    model.lanes.forEach((name, row) => {
      const y = PAD3 + row * ROW;
      const lane = frame?.lanes.get(name);
      parts.push(
        `<g class="lane" data-lane="${escapeMarkup(name)}">`,
        `<text x="${PAD3}" y="${y + 24}" fill="${p.ink}" font-family="${escapeMarkup(fonts.mono)}" font-size="13">${escapeMarkup(name)}</text>`
      );
      for (const segment of lane?.segments ?? []) {
        const fill = segment.spell === "running" ? p.accent : p.surface;
        const stroke = segment.spell === "running" ? p.accent : p.muted;
        const dash = segment.spell === "waiting" ? ` stroke-dasharray="4 3"` : "";
        parts.push(
          `<rect class="segment ${segment.spell}" x="${x(segment.from)}" y="${y + 8}" width="${Math.max(1, (segment.to - segment.from) * scale)}" height="22" fill="${fill}" stroke="${stroke}"${dash}/>`
        );
      }
      if (lane?.ended !== void 0) {
        const end = lane.segments.at(-1)?.to ?? 0;
        const colour = lane.ended === "done" ? p.ink : p.stop;
        const mark = lane.ended === "done" ? "\u2713" : "\u2715";
        parts.push(
          `<text class="end ${lane.ended}" x="${x(end) + 4}" y="${y + 24}" fill="${colour}" font-family="${escapeMarkup(fonts.text)}" font-size="14">${mark}</text>`
        );
      }
      parts.push("</g>");
    });
    const now = x(frame?.time ?? 0);
    parts.push(
      `<line class="now" x1="${now}" y1="${PAD3}" x2="${now}" y2="${height - 20}" stroke="${p.lamp}" stroke-width="2"/>`,
      `<text x="${now}" y="${height - 6}" fill="${p.muted}" font-family="${escapeMarkup(fonts.mono)}" font-size="12">${(frame?.time ?? 0).toFixed(3)} s</text>`,
      "</svg>"
    );
    return parts.join("");
  }
  var timeLanesType = (container, run, stepper) => {
    const model = timeLanes(run);
    const show = () => {
      container.innerHTML = laneMarkup(model, stepper.at, themePalette());
    };
    stepper.onChange(show);
    show();
  };

  // src/index.ts
  var types = /* @__PURE__ */ new Map([
    ["P26", flowMap],
    ["P03", timeLanesType],
    ["P04", resourceBoxes]
  ]);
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
    drawType(container, run, stepper, entry);
    return stepper;
  }
  return __toCommonJS(index_exports);
})();

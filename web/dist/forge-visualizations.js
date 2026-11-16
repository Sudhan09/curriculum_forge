"use strict";
var forgeVisualizations = (() => {
  var __defProp = Object.defineProperty;
  var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
  var __getOwnPropNames = Object.getOwnPropertyNames;
  var __hasOwnProp = Object.prototype.hasOwnProperty;
  var __export = (target, all) => {
    for (var name2 in all)
      __defProp(target, name2, { get: all[name2], enumerable: true });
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
    boot: () => boot,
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
    /** Calls the listener with the index after every move, and when play starts or stops. */
    onChange(listener) {
      this.listeners.push(listener);
    }
    tell() {
      for (const listener of this.listeners) {
        listener(this.index);
      }
    }
    /** Shows the step at this index, kept inside the run. */
    seek(index) {
      const last = Math.max(this.steps.length - 1, 0);
      const next = Math.min(Math.max(Math.trunc(index), 0), last);
      if (next !== this.index) {
        this.index = next;
        this.tell();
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
      this.tell();
    }
    pause() {
      if (this.stop === void 0) {
        return;
      }
      this.stop();
      this.stop = void 0;
      this.tell();
    }
    /** The values at this step that differ from the last step of the same function, or are new there. */
    changed() {
      const step = this.step;
      if (step === void 0) {
        return [];
      }
      const earlier = this.steps.slice(0, this.index).reverse().find((s) => s.function === step.function);
      return Object.entries(step.values ?? {}).filter(([name2, value]) => JSON.stringify(earlier?.values?.[name2]) !== JSON.stringify(value)).map(([name2]) => name2);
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
  function oneCall(run, main, named) {
    const first = run.steps.find(
      (s) => (named === void 0 || s.function === named) && s.values !== void 0 && main in s.values
    );
    if (first === void 0) {
      return () => false;
    }
    return (step) => step.file === first.file && step.function === first.function && (step.call ?? void 0) === (first.call ?? void 0);
  }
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
    return Object.entries(values ?? {}).map(([name2, value]) => `${name2}=${shown(value, 18)}`).join(", ");
  }
  function flowModel(run) {
    const files = [];
    const cards = /* @__PURE__ */ new Map();
    const values = /* @__PURE__ */ new Map();
    const errors = /* @__PURE__ */ new Set();
    const stack = [];
    const frames = [];
    for (const step of run.steps) {
      let signal;
      const file = step.file ?? "?";
      const id = `${file}:${step.function}`;
      const call = step.call ?? void 0;
      const own = step.function !== "<module>" && !step.event.startsWith("task_");
      const top = stack.at(-1);
      const onTop = top !== void 0 && top.card === id && top.call === call;
      if (own && step.event === "call") {
        if (!files.includes(file)) {
          files.push(file);
        }
        if (!cards.has(id)) {
          const column = files.indexOf(file) + 1;
          const row = [...cards.values()].filter((c) => c.column === column).length;
          cards.set(id, { id, file, name: step.function, column, row });
        }
        signal = { from: top?.card ?? START, to: id, kind: "call" };
        stack.push({ card: id, call });
        errors.delete(id);
        values.set(id, `\u2192 ${argumentsOf(step.values)}`);
      } else if (own && step.event === "resume") {
        stack.push({ card: id, call });
      } else if (own && step.event === "suspend" && onTop) {
        stack.pop();
      } else if (own && step.event === "exception") {
        values.set(id, `\u2715 ${step.exception ?? "an exception"} raised`);
      } else if (own && (step.event === "return" || step.event === "unwind") && onTop) {
        stack.pop();
        const to = stack.at(-1)?.card ?? END;
        if (step.event === "unwind") {
          signal = { from: id, to, kind: "error" };
          errors.add(id);
          values.set(id, `\u2715 ${step.exception ?? "an exception"}`);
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
    map.columns.forEach((name2, n) => {
      parts.push(text(PAD + n * (COLUMN + GAP), 26, p.muted, fonts.mono, 13, name2));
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
    const fixed = Number(values.capacity);
    const counted = [Number.isFinite(fixed) ? void 0 : values.capacity, values.used, values.free];
    const names = counted.filter((n) => n !== void 0);
    const inCall = oneCall(run, names[0] ?? "", values.function);
    const latest = /* @__PURE__ */ new Map();
    const frames = [];
    let before = { capacity: void 0, used: void 0, event: void 0 };
    for (const step of run.steps) {
      for (const [name2, value] of inCall(step) ? Object.entries(step.values ?? {}) : []) {
        if (names.includes(name2) && typeof value === "number") {
          latest.set(name2, value);
        } else if (names.includes(name2)) {
          latest.delete(name2);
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
      ...entry.values?.free === void 0 ? {} : { free: entry.values.free },
      ...entry.function === void 0 ? {} : { function: entry.function }
    });
    const show = () => {
      container.innerHTML = resourceMarkup(frames, stepper.at, themePalette());
    };
    stepper.onChange(show);
    show();
  };

  // src/types/state-map.ts
  function name(value) {
    return typeof value === "string" ? value : JSON.stringify(value) ?? String(value);
  }
  function stateModel(run, values) {
    const inCall = oneCall(run, values.state, values.function);
    const states = [];
    const moves = [];
    const frames = [];
    let state;
    let event;
    let guard;
    for (const step of run.steps) {
      const seen = inCall(step) ? step.values ?? {} : {};
      const before = state;
      if (values.state in seen) {
        state = name(seen[values.state]);
        if (!states.includes(state)) {
          states.push(state);
        }
      }
      if (values.event !== void 0 && values.event in seen) {
        event = name(seen[values.event]);
      }
      if (values.guard !== void 0 && typeof seen[values.guard] === "boolean") {
        guard = seen[values.guard];
      }
      let took;
      if (before !== void 0 && state !== void 0 && state !== before) {
        took = { from: before, to: state };
        if (!moves.some((m) => m.from === before && m.to === state)) {
          moves.push(took);
        }
      }
      frames.push({ state, took, event, guard });
    }
    return { states, moves, frames };
  }
  var BOX = 120;
  var GAP3 = 70;
  var HIGH = 44;
  var PAD3 = 16;
  var TOP = 90;
  function centre(map, state) {
    return PAD3 + map.states.indexOf(state) * (BOX + GAP3) + BOX / 2;
  }
  function label2(x, y, fill, font, size, body) {
    return `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(font)}" font-size="${size}" text-anchor="middle">${escapeMarkup(body)}</text>`;
  }
  function stateMarkup(map, at, p) {
    const frame = map.frames[at];
    const width = PAD3 * 2 + Math.max(1, map.states.length) * (BOX + GAP3) - GAP3;
    const height = TOP * 2 + HIGH + 40;
    const parts = [
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="State map">`,
      `<rect width="${width}" height="${height}" fill="${p.bg}"/>`
    ];
    for (const move of map.moves) {
      const from = centre(map, move.from);
      const to = centre(map, move.to);
      const forward = to > from;
      const y = forward ? TOP : TOP + HIGH;
      const bend = forward ? TOP - 60 : TOP + HIGH + 60;
      const took = frame?.took?.from === move.from && frame.took.to === move.to;
      parts.push(
        `<path class="move${took ? " took" : ""}" d="M ${from} ${y} Q ${(from + to) / 2} ${bend} ${to} ${y}" fill="none" stroke="${took ? p.accent : p.muted}" stroke-width="${took ? 4 : 1.5}"/>`
      );
    }
    for (const state of map.states) {
      const x = centre(map, state) - BOX / 2;
      const current = frame?.state === state;
      const exit = !map.moves.some((m) => m.from === state);
      parts.push(
        `<g class="state${current ? " current" : ""}${exit ? " exit" : ""}">`,
        `<rect x="${x}" y="${TOP}" width="${BOX}" height="${HIGH}" rx="22" fill="${current ? p.accent : p.surface}" stroke="${p.ink}" stroke-width="${exit ? 3 : 1.5}"/>`,
        label2(x + BOX / 2, TOP + 27, current ? p.accentInk : p.ink, fonts.mono, 13, state),
        "</g>"
      );
    }
    const notes = [
      frame?.event === void 0 ? "" : `event: ${frame.event}`,
      frame?.guard === void 0 ? "" : `guard: ${frame.guard}`,
      frame?.took === void 0 ? "" : `moved ${frame.took.from} \u2192 ${frame.took.to}`
    ].filter((n) => n !== "");
    if (frame?.state === void 0) {
      notes.push("no recorded state yet");
    }
    parts.push(label2(width / 2, height - 14, p.muted, fonts.mono, 12, notes.join(" \xB7 ")), "</svg>");
    return parts.join("");
  }
  var stateMap = (container, run, stepper, entry) => {
    const map = stateModel(run, {
      state: entry.values?.state ?? "state",
      ...entry.values?.event === void 0 ? {} : { event: entry.values.event },
      ...entry.values?.guard === void 0 ? {} : { guard: entry.values.guard },
      ...entry.function === void 0 ? {} : { function: entry.function }
    });
    const show = () => {
      container.innerHTML = stateMarkup(map, stepper.at, themePalette());
    };
    stepper.onChange(show);
    show();
  };

  // src/types/time-lanes.ts
  var MAIN = "main";
  function copy(live, time) {
    const out = /* @__PURE__ */ new Map();
    for (const [name2, lane] of live) {
      const open = lane.frame.ended === void 0 && time > lane.since;
      const segments = open ? [...lane.frame.segments, { from: lane.since, to: time, spell: lane.spell }] : [...lane.frame.segments];
      out.set(name2, { segments, ended: lane.frame.ended });
    }
    return out;
  }
  function labelled(keys, names) {
    const label3 = (key) => names.get(key) ?? MAIN;
    return keys.map(
      (key) => keys.filter((k) => label3(k) === label3(key)).length > 1 && key !== MAIN ? `${label3(key)} #${key.slice(5)}` : label3(key)
    );
  }
  function timeLanes(run) {
    const keys = [];
    const names = /* @__PURE__ */ new Map();
    const live = /* @__PURE__ */ new Map();
    const frames = [];
    let time = 0;
    const laneFor = (key) => {
      let lane = live.get(key);
      if (lane === void 0) {
        keys.push(key);
        lane = { depth: 0, since: time, spell: "running", frame: { segments: [], ended: void 0 } };
        live.set(key, lane);
      }
      return lane;
    };
    const close = (lane, next) => {
      if (time > lane.since) {
        lane.frame.segments.push({ from: lane.since, to: time, spell: lane.spell });
      }
      lane.since = time;
      lane.spell = next;
    };
    for (const step of run.steps) {
      time = Math.max(time, step.time ?? time);
      const task = step.task_id ?? step.task ?? void 0;
      if (step.event.startsWith("task_") && task !== void 0) {
        const main = live.get(MAIN);
        if (main?.spell === "running") {
          close(main, "waiting");
        }
        const key = `task:${task}`;
        names.set(key, step.task ?? String(task));
        const lane = laneFor(key);
        if (step.event === "task_start") {
          lane.depth += 1;
          lane.frame.ended = void 0;
        } else if (step.event === "task_wait") {
          close(lane, "waiting");
        } else if (step.event === "task_resume") {
          close(lane, "running");
        } else if (step.event === "task_end") {
          lane.depth = Math.max(0, lane.depth - 1);
          if (lane.depth === 0) {
            close(lane, "running");
            lane.frame.ended = step.exception === "CancelledError" ? "cancelled" : step.exception ? "failed" : "done";
          }
        }
      } else if (task === void 0) {
        const main = laneFor(MAIN);
        if (main.spell === "waiting") {
          close(main, "running");
        }
      }
      frames.push({ time, lanes: copy(live, time) });
    }
    const labels = labelled(keys, names);
    const byLabel = (lanes) => new Map([...lanes].map(([key, frame]) => [labels[keys.indexOf(key)] ?? key, frame]));
    return { lanes: labels, last: time, frames: frames.map((f) => ({ time: f.time, lanes: byLabel(f.lanes) })) };
  }
  var LABEL = 120;
  var ROW = 40;
  var TRACK = 640;
  var PAD4 = 16;
  function laneMarkup(model, at, p) {
    const frame = model.frames[at];
    const width = PAD4 * 2 + LABEL + TRACK;
    const height = PAD4 * 2 + Math.max(1, model.lanes.length) * ROW + 24;
    const scale = model.last > 0 ? TRACK / model.last : 0;
    const x = (time) => PAD4 + LABEL + time * scale;
    const parts = [
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Time lanes">`,
      `<rect width="${width}" height="${height}" fill="${p.bg}"/>`
    ];
    model.lanes.forEach((name2, row) => {
      const y = PAD4 + row * ROW;
      const lane = frame?.lanes.get(name2);
      parts.push(
        `<g class="lane" data-lane="${escapeMarkup(name2)}">`,
        `<text x="${PAD4}" y="${y + 24}" fill="${p.ink}" font-family="${escapeMarkup(fonts.mono)}" font-size="13">${escapeMarkup(name2)}</text>`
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
      `<line class="now" x1="${now}" y1="${PAD4}" x2="${now}" y2="${height - 20}" stroke="${p.lamp}" stroke-width="2"/>`,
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

  // src/types/vector-neighbours.ts
  function numbers(value) {
    return Array.isArray(value) && value.length > 0 && value.every((v) => typeof v === "number") ? value : void 0;
  }
  function vectorsOf(value) {
    const entries = Array.isArray(value) ? value.map((v, n) => [String(n), v]) : value !== null && typeof value === "object" ? Object.entries(value) : [];
    return entries.flatMap(([id, v]) => {
      const vector = numbers(v);
      return vector === void 0 ? [] : [[id, vector]];
    });
  }
  function distanceOf(distances, id) {
    const value = Array.isArray(distances) ? distances[Number(id)] : distances !== null && typeof distances === "object" ? distances[id] : void 0;
    return typeof value === "number" ? value : void 0;
  }
  function neighbourModel(run, values) {
    const latest = /* @__PURE__ */ new Map();
    const { function: named, ...read } = values;
    const names = Object.values(read);
    const inCall = oneCall(run, values.vectors, named);
    return run.steps.map((step) => {
      for (const [name2, value] of inCall(step) ? Object.entries(step.values ?? {}) : []) {
        if (names.includes(name2)) {
          latest.set(name2, value);
        }
      }
      const distances = values.distances === void 0 ? void 0 : latest.get(values.distances);
      const points = vectorsOf(latest.get(values.vectors)).map(([id, vector]) => ({
        id,
        vector,
        distance: distanceOf(distances, id)
      }));
      const chosen = values.neighbours === void 0 ? void 0 : latest.get(values.neighbours);
      const metric = values.metric === void 0 ? void 0 : latest.get(values.metric);
      return {
        points,
        query: numbers(latest.get(values.query)),
        neighbours: Array.isArray(chosen) ? chosen.map((c) => String(c)) : [],
        metric: typeof metric === "string" ? metric : void 0
      };
    });
  }
  var SIZE = 360;
  var PAD5 = 28;
  var SIDE = 230;
  function neighbourMarkup(frames, at, p) {
    const frame = frames[at];
    const width = SIZE + SIDE + PAD5 * 2;
    const height = SIZE + PAD5 * 2;
    const parts = [
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Vector neighbours">`,
      `<rect width="${width}" height="${height}" fill="${p.bg}"/>`
    ];
    const text2 = (x, y, fill, body) => `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(fonts.mono)}" font-size="12">${escapeMarkup(body)}</text>`;
    if (frame === void 0 || frame.points.length === 0 || frame.query === void 0) {
      parts.push(text2(PAD5, PAD5 + 12, p.muted, "no recorded vectors and query yet"), "</svg>");
      return parts.join("");
    }
    const all = [...frame.points.map((pt) => pt.vector), frame.query];
    const axis = (list) => {
      const low = Math.min(...list);
      const half = Math.max(...list) / 2 - low / 2;
      return (v) => half > 0 ? (v / 2 - low / 2) / half : 0.5;
    };
    const ax = axis(all.map((v) => v[0] ?? 0));
    const ay = axis(all.map((v) => v[1] ?? 0));
    const place = (v) => [PAD5 + ax(v[0] ?? 0) * SIZE, PAD5 + SIZE - ay(v[1] ?? 0) * SIZE];
    const [qx, qy] = place(frame.query);
    for (const point of frame.points) {
      const [x, y] = place(point.vector);
      if (!Number.isFinite(x) || !Number.isFinite(y)) {
        continue;
      }
      const near = frame.neighbours.includes(point.id);
      if (near) {
        parts.push(
          `<line class="link" x1="${qx}" y1="${qy}" x2="${x}" y2="${y}" stroke="${p.accent}" stroke-width="2"/>`
        );
      }
      parts.push(
        `<circle class="point${near ? " neighbour" : ""}" cx="${x}" cy="${y}" r="7" fill="${near ? p.accent : p.surface}" stroke="${p.ink}"/>`,
        text2(x + 10, y + 4, p.ink, point.id)
      );
    }
    parts.push(
      `<rect class="query" x="${qx - 7}" y="${qy - 7}" width="14" height="14" fill="${p.lamp}" stroke="${p.ink}"/>`,
      text2(qx + 10, qy + 4, p.ink, "query")
    );
    const dimensions = Math.max(...all.map((v) => v.length));
    const lines = [
      `metric: ${frame.metric ?? "not recorded"}`,
      dimensions > 2 ? `projected: first 2 of ${dimensions} numbers` : `${dimensions} numbers, drawn as recorded`,
      "distance to the query:",
      ...[...frame.points].sort((a, b) => (a.distance ?? Number.POSITIVE_INFINITY) - (b.distance ?? Number.POSITIVE_INFINITY)).map(
        (pt) => `${frame.neighbours.includes(pt.id) ? "\u25B6" : " "} ${pt.id}: ${pt.distance === void 0 ? "not recorded" : shown(pt.distance, 12)}`
      )
    ];
    lines.forEach((line, n) => {
      parts.push(text2(PAD5 * 2 + SIZE, PAD5 + 12 + n * 18, n === 1 && dimensions > 2 ? p.stop : p.muted, line));
    });
    parts.push("</svg>");
    return parts.join("");
  }
  var vectorNeighbours = (container, run, stepper, entry) => {
    const v = entry.values ?? {};
    const frames = neighbourModel(run, {
      vectors: v.vectors ?? "vectors",
      query: v.query ?? "query",
      ...v.distances === void 0 ? {} : { distances: v.distances },
      ...v.neighbours === void 0 ? {} : { neighbours: v.neighbours },
      ...v.metric === void 0 ? {} : { metric: v.metric },
      ...entry.function === void 0 ? {} : { function: entry.function }
    });
    const show = () => {
      container.innerHTML = neighbourMarkup(frames, stepper.at, themePalette());
    };
    stepper.onChange(show);
    show();
  };

  // src/dispatch.ts
  var types = /* @__PURE__ */ new Map([
    ["P26", flowMap],
    ["P03", timeLanesType],
    ["P04", resourceBoxes],
    ["P02", stateMap],
    ["P19", vectorNeighbours]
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

  // src/page.ts
  function button(doc, label3) {
    const made = doc.createElement("button");
    made.type = "button";
    made.textContent = label3;
    return made;
  }
  function controls(doc, figure, stepper) {
    const bar = doc.createElement("div");
    bar.className = "controls";
    const back = button(doc, "\u25C0 Back");
    const play = button(doc, "Play");
    const next = button(doc, "Next \u25B6");
    const slider = doc.createElement("input");
    slider.type = "range";
    slider.min = "0";
    slider.max = String(Math.max(0, stepper.steps.length - 1));
    slider.setAttribute("aria-label", "Step");
    const where = doc.createElement("span");
    const update = () => {
      slider.value = String(stepper.at);
      where.textContent = `step ${stepper.at + 1} of ${Math.max(1, stepper.steps.length)}`;
      play.textContent = stepper.playing ? "Pause" : "Play";
    };
    back.addEventListener("click", () => {
      stepper.pause();
      stepper.back();
      update();
    });
    next.addEventListener("click", () => {
      stepper.pause();
      stepper.next();
      update();
    });
    play.addEventListener("click", () => {
      if (stepper.playing) {
        stepper.pause();
      } else {
        stepper.play();
      }
      update();
    });
    slider.addEventListener("input", () => {
      stepper.pause();
      stepper.seek(Number(slider.value));
      update();
    });
    stepper.onChange(update);
    update();
    bar.append(back, play, next, slider, where);
    figure.append(bar);
  }
  function boot(doc) {
    const text2 = doc.getElementById("forge-data")?.textContent;
    if (text2 === void 0 || text2 === null) {
      return;
    }
    const data = JSON.parse(text2);
    const runs = new Map(Object.entries(data.runs));
    for (const figure of doc.querySelectorAll("figure.visualization")) {
      const entry = data.entries[Number(figure.dataset.entry)];
      const canvas = doc.createElement("div");
      figure.append(canvas);
      try {
        if (entry === void 0 || entry === null) {
          throw new Error("the page holds no entry for it");
        }
        controls(doc, figure, draw(entry, canvas, runs));
      } catch (error) {
        canvas.textContent = `This picture could not be drawn: ${error instanceof Error ? error.message : String(error)}`;
      }
    }
  }

  // src/index.ts
  if (typeof document !== "undefined") {
    boot(document);
  }
  return __toCommonJS(index_exports);
})();

import { fonts, type Palette, themePalette } from "../colours";
import type { Draw } from "../draw";
import { escapeMarkup, oneCall } from "../draw";
import type { RecordedRun } from "../recording";

/** Which recorded values a state map reads: the state, optionally the event that moved it and a guard's result, and whose call. */
export interface StateValues {
  state: string;
  event?: string;
  guard?: string;
  function?: string;
}

/** One move between two states. */
export interface Move {
  from: string;
  to: string;
}

/** The map after one step: the state, the move this step took, and the event and guard recorded with it. */
export interface StateFrame {
  state: string | undefined;
  took: Move | undefined;
  event: string | undefined;
  guard: boolean | undefined;
}

/** The state map of a run: every state seen, every move the code took, and a frame per step. */
export interface StateMap {
  states: string[];
  moves: Move[];
  frames: StateFrame[];
}

function name(value: unknown): string {
  return typeof value === "string" ? value : (JSON.stringify(value) ?? String(value));
}

/** Works out the map from one call's recorded values; a state or move appears only once the run shows it. */
export function stateModel(run: RecordedRun, values: StateValues): StateMap {
  const inCall = oneCall(run, values.state, values.function);
  const states: string[] = [];
  const moves: Move[] = [];
  const frames: StateFrame[] = [];
  let state: string | undefined;
  let event: string | undefined;
  let guard: boolean | undefined;
  for (const step of run.steps) {
    const seen = inCall(step) ? (step.values ?? {}) : {};
    const before = state;
    if (Object.hasOwn(seen, values.state)) {
      state = name(seen[values.state]);
      if (!states.includes(state)) {
        states.push(state);
      }
    }
    if (values.event !== undefined && Object.hasOwn(seen, values.event)) {
      event = name(seen[values.event]);
    }
    if (values.guard !== undefined && Object.hasOwn(seen, values.guard)) {
      const recorded = seen[values.guard];
      guard = typeof recorded === "boolean" ? recorded : undefined;
    }
    let took: Move | undefined;
    if (before !== undefined && state !== undefined && state !== before) {
      took = { from: before, to: state };
      if (!moves.some((m) => m.from === before && m.to === state)) {
        moves.push(took);
      }
    }
    frames.push({ state, took, event, guard });
  }
  return { states, moves, frames };
}

const BOX = 120;
const GAP = 70;
const HIGH = 44;
const PAD = 16;
const TOP = 90;

function centre(map: StateMap, state: string): number {
  return PAD + map.states.indexOf(state) * (BOX + GAP) + BOX / 2;
}

function label(x: number, y: number, fill: string, font: string, size: number, body: string): string {
  return `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(font)}" font-size="${size}" text-anchor="middle">${escapeMarkup(body)}</text>`;
}

/** The map's SVG markup at one step: states in order of first sight, forward moves above and backward ones below. */
export function stateMarkup(map: StateMap, at: number, p: Palette): string {
  const frame = map.frames[at];
  const width = PAD * 2 + Math.max(1, map.states.length) * (BOX + GAP) - GAP;
  const height = TOP * 2 + HIGH + 40;
  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="State map">`,
    `<rect width="${width}" height="${height}" fill="${p.bg}"/>`,
  ];
  for (const move of map.moves) {
    const from = centre(map, move.from);
    const to = centre(map, move.to);
    const forward = to > from;
    const y = forward ? TOP : TOP + HIGH;
    const bend = forward ? TOP - 60 : TOP + HIGH + 60;
    const took = frame?.took?.from === move.from && frame.took.to === move.to;
    parts.push(
      `<path class="move${took ? " took" : ""}" d="M ${from} ${y} Q ${(from + to) / 2} ${bend} ${to} ${y}" fill="none" stroke="${took ? p.accent : p.muted}" stroke-width="${took ? 4 : 1.5}"/>`,
    );
  }
  for (const state of map.states) {
    const x = centre(map, state) - BOX / 2;
    const current = frame?.state === state;
    const exit = !map.moves.some((m) => m.from === state);
    parts.push(
      `<g class="state${current ? " current" : ""}${exit ? " exit" : ""}">`,
      `<rect x="${x}" y="${TOP}" width="${BOX}" height="${HIGH}" rx="22" fill="${current ? p.accent : p.surface}" stroke="${p.ink}" stroke-width="${exit ? 3 : 1.5}"/>`,
      label(x + BOX / 2, TOP + 27, current ? p.accentInk : p.ink, fonts.mono, 13, state),
      "</g>",
    );
  }
  const notes = [
    frame?.event === undefined ? "" : `event: ${frame.event}`,
    frame?.guard === undefined ? "" : `guard: ${frame.guard}`,
    frame?.took === undefined ? "" : `moved ${frame.took.from} → ${frame.took.to}`,
  ].filter((n) => n !== "");
  if (frame?.state === undefined) {
    notes.push("no recorded state yet");
  }
  parts.push(label(width / 2, height - 14, p.muted, fonts.mono, 12, notes.join(" · ")), "</svg>");
  return parts.join("");
}

/** P02: the current state, the moves the code took, guards and exits, with the move each step took. */
export const stateMap: Draw = (container, run, stepper, entry) => {
  const map = stateModel(run, {
    state: entry.values?.state ?? "state",
    ...(entry.values?.event === undefined ? {} : { event: entry.values.event }),
    ...(entry.values?.guard === undefined ? {} : { guard: entry.values.guard }),
    ...(entry.function === undefined ? {} : { function: entry.function }),
  });
  const show = (): void => {
    container.innerHTML = stateMarkup(map, stepper.at, themePalette());
  };
  stepper.onChange(show);
  show();
};

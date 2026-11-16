import { fonts, type Palette, themePalette, valueColour } from "../colours";
import type { Draw } from "../draw";
import { escapeMarkup, shown } from "../draw";
import type { RecordedRun } from "../recording";

export const START = "START";
export const END = "END";

/** One function's card, in the column of the file it lives in. */
export interface Card {
  id: string;
  file: string;
  name: string;
  column: number;
  row: number;
}

/** One hand-off: a call from caller to callee, or an answer or an error riding back. */
export interface Signal {
  from: string;
  to: string;
  kind: "call" | "answer" | "error";
}

/** The map after one step: the hand-off it made, each card's latest value, and the cards that raised. */
export interface Frame {
  signal: Signal | undefined;
  values: ReadonlyMap<string, string>;
  errors: ReadonlySet<string>;
}

/** The flow map of a run: its columns, START and END first and last, its cards and a frame per step. */
export interface FlowMap {
  columns: string[];
  cards: Card[];
  frames: Frame[];
}

function argumentsOf(values: Record<string, unknown> | undefined): string {
  return Object.entries(values ?? {})
    .map(([name, value]) => `${name}=${shown(value, 18)}`)
    .join(", ");
}

/** Works out the whole map from a run; each frame depends only on the steps before it. */
export function flowModel(run: RecordedRun): FlowMap {
  const files: string[] = [];
  const cards = new Map<string, Card>();
  const values = new Map<string, string>();
  const errors = new Set<string>();
  const stack: { card: string; call: number | undefined }[] = [];
  const frames: Frame[] = [];
  for (const step of run.steps) {
    let signal: Signal | undefined;
    const file = step.file ?? "?";
    const id = `${file}:${step.function}`;
    const call = step.call ?? undefined;
    const own = step.function !== "<module>" && !step.event.startsWith("task_");
    const top = stack.at(-1);
    const onTop = top !== undefined && top.card === id && top.call === call;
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
      values.set(id, `→ ${argumentsOf(step.values)}`);
    } else if (own && step.event === "resume") {
      stack.push({ card: id, call });
    } else if (own && step.event === "suspend" && onTop) {
      stack.pop();
    } else if (own && step.event === "exception") {
      values.set(id, `✕ ${step.exception ?? "an exception"} raised`);
    } else if (own && (step.event === "return" || step.event === "unwind") && onTop) {
      stack.pop();
      const to = stack.at(-1)?.card ?? END;
      if (step.event === "unwind") {
        signal = { from: id, to, kind: "error" };
        errors.add(id);
        values.set(id, `✕ ${step.exception ?? "an exception"}`);
      } else {
        signal = { from: id, to, kind: "answer" };
        values.set(id, `↩ ${shown(step.returned)}`);
      }
    }
    frames.push({ signal, values: new Map(values), errors: new Set(errors) });
  }
  return { columns: [START, ...files, END], cards: [...cards.values()], frames };
}

const COLUMN = 210;
const GAP = 40;
const CARD = 64;
const HEADER = 44;
const PAD = 16;

interface Box {
  x: number;
  y: number;
}

function boxOf(map: FlowMap, id: string): Box {
  if (id === START) {
    return { x: PAD, y: HEADER };
  }
  if (id === END) {
    return { x: PAD + (map.columns.length - 1) * (COLUMN + GAP), y: HEADER };
  }
  const card = map.cards.find((c) => c.id === id);
  return { x: PAD + (card?.column ?? 0) * (COLUMN + GAP), y: HEADER + (card?.row ?? 0) * (CARD + PAD) };
}

function text(x: number, y: number, fill: string, font: string, size: number, body: string): string {
  return `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(font)}" font-size="${size}">${escapeMarkup(body)}</text>`;
}

function box(id: string, title: string, under: string, underFill: string, at: Box, edge: string, p: Palette): string {
  return [
    `<g class="card" data-card="${escapeMarkup(id)}">`,
    `<rect x="${at.x}" y="${at.y}" width="${COLUMN}" height="${CARD}" rx="8" fill="${p.surface}" stroke="${edge}" stroke-width="2"/>`,
    text(at.x + 10, at.y + 22, p.ink, fonts.text, 15, title),
    text(at.x + 10, at.y + 50, underFill, fonts.mono, 12, under),
    "</g>",
  ].join("");
}

/** The map's SVG markup at one step; every recorded text in it is escaped. */
export function flowMarkup(map: FlowMap, at: number, p: Palette): string {
  const frame = map.frames[at];
  const before = at > 0 ? map.frames[at - 1] : undefined;
  const width = PAD * 2 + map.columns.length * COLUMN + (map.columns.length - 1) * GAP;
  const rows = Math.max(1, ...map.cards.map((c) => c.row + 1));
  const height = HEADER + rows * (CARD + PAD) + PAD;
  const signal = frame?.signal;
  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Flow map">`,
    `<rect width="${width}" height="${height}" fill="${p.bg}"/>`,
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
    const active = signal !== undefined && (signal.from === card.id || signal.to === card.id);
    const edge = frame?.errors.has(card.id) ? p.stop : active ? p.accent : p.muted;
    parts.push(box(card.id, card.name, value, valueColour(p, changed), boxOf(map, card.id), edge, p));
  }
  if (signal !== undefined) {
    const from = boxOf(map, signal.from);
    const to = boxOf(map, signal.to);
    const colour = signal.kind === "error" ? p.stop : signal.kind === "answer" ? p.lamp : p.accent;
    const fromX = from.x + (to.x >= from.x ? COLUMN : 0);
    const toX = to.x + (to.x >= from.x ? 0 : COLUMN);
    parts.push(
      `<line class="signal ${signal.kind}" x1="${fromX}" y1="${from.y + CARD / 2}" x2="${toX}" y2="${to.y + CARD / 2}" stroke="${colour}" stroke-width="3"/>`,
    );
  }
  parts.push("</svg>");
  return parts.join("");
}

/** P26: START, a column per code file with a card per function, and END; calls go out, answers and errors ride back. */
export const flowMap: Draw = (container, run, stepper) => {
  const map = flowModel(run);
  const show = (): void => {
    container.innerHTML = flowMarkup(map, stepper.at, themePalette());
  };
  stepper.onChange(show);
  show();
};

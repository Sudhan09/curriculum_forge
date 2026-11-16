import { fonts, type Palette, themePalette } from "../colours";
import type { Draw } from "../draw";
import { escapeMarkup } from "../draw";
import type { RecordedRun } from "../recording";

/** How a stretch of a lane was spent: running its code, or waiting for something else. */
export type Spell = "running" | "waiting";

/** One stretch of a lane between two recorded times. */
export interface Segment {
  from: number;
  to: number;
  spell: Spell;
}

/** A lane's state after one step: its stretches so far, and how it ended if it has. */
export interface LaneFrame {
  segments: Segment[];
  ended: "done" | "cancelled" | "failed" | undefined;
}

/** The time lanes of a run: a lane per task and one for code outside tasks, the last time, and each lane after each step. */
export interface TimeLanes {
  lanes: string[];
  last: number;
  frames: { time: number; lanes: ReadonlyMap<string, LaneFrame> }[];
}

interface Live {
  depth: number;
  since: number;
  spell: Spell;
  frame: LaneFrame;
}

/** The main lane, for code outside every task. */
export const MAIN = "main";

function copy(live: Map<string, Live>, time: number): Map<string, LaneFrame> {
  const out = new Map<string, LaneFrame>();
  for (const [name, lane] of live) {
    const open = lane.frame.ended === undefined && time > lane.since;
    const segments = open
      ? [...lane.frame.segments, { from: lane.since, to: time, spell: lane.spell }]
      : [...lane.frame.segments];
    out.set(name, { segments, ended: lane.frame.ended });
  }
  return out;
}

/** Each lane's label: its task's name, with the task's number when two tasks share a name. */
function labelled(keys: string[], names: Map<string, string>): string[] {
  const label = (key: string): string => names.get(key) ?? MAIN;
  return keys.map((key) =>
    keys.filter((k) => label(k) === label(key)).length > 1 && key !== MAIN
      ? `${label(key)} #${key.slice(5)}`
      : label(key),
  );
}

/** Works out every lane from a run; each frame depends only on the steps before it. */
export function timeLanes(run: RecordedRun): TimeLanes {
  const keys: string[] = [];
  const names = new Map<string, string>();
  const live = new Map<string, Live>();
  const frames: { time: number; lanes: Map<string, LaneFrame> }[] = [];
  let time = 0;
  const laneFor = (key: string): Live => {
    let lane = live.get(key);
    if (lane === undefined) {
      keys.push(key);
      lane = { depth: 0, since: time, spell: "running", frame: { segments: [], ended: undefined } };
      live.set(key, lane);
    }
    return lane;
  };
  const close = (lane: Live, next: Spell): void => {
    if (time > lane.since) {
      lane.frame.segments.push({ from: lane.since, to: time, spell: lane.spell });
    }
    lane.since = time;
    lane.spell = next;
  };
  for (const step of run.steps) {
    time = Math.max(time, step.time ?? time);
    const task = step.task_id ?? step.task ?? undefined;
    if (step.event.startsWith("task_") && task !== undefined) {
      const main = live.get(MAIN);
      if (main?.spell === "running") {
        close(main, "waiting");
      }
      const key = `task:${task}`;
      names.set(key, step.task ?? String(task));
      const lane = laneFor(key);
      if (step.event === "task_start") {
        lane.depth += 1;
        lane.frame.ended = undefined;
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
    } else if (task === undefined) {
      const main = laneFor(MAIN);
      if (main.spell === "waiting") {
        close(main, "running");
      }
    }
    frames.push({ time, lanes: copy(live, time) });
  }
  const labels = labelled(keys, names);
  const byLabel = (lanes: Map<string, LaneFrame>): Map<string, LaneFrame> =>
    new Map([...lanes].map(([key, frame]) => [labels[keys.indexOf(key)] ?? key, frame]));
  return { lanes: labels, last: time, frames: frames.map((f) => ({ time: f.time, lanes: byLabel(f.lanes) })) };
}

const LABEL = 120;
const ROW = 40;
const TRACK = 640;
const PAD = 16;

/** The lanes' SVG markup at one step; every recorded text in it is escaped. */
export function laneMarkup(model: TimeLanes, at: number, p: Palette): string {
  const frame = model.frames[at];
  const width = PAD * 2 + LABEL + TRACK;
  const height = PAD * 2 + Math.max(1, model.lanes.length) * ROW + 24;
  const scale = model.last > 0 ? TRACK / model.last : 0;
  const x = (time: number): number => PAD + LABEL + time * scale;
  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Time lanes">`,
    `<rect width="${width}" height="${height}" fill="${p.bg}"/>`,
  ];
  model.lanes.forEach((name, row) => {
    const y = PAD + row * ROW;
    const lane = frame?.lanes.get(name);
    parts.push(
      `<g class="lane" data-lane="${escapeMarkup(name)}">`,
      `<text x="${PAD}" y="${y + 24}" fill="${p.ink}" font-family="${escapeMarkup(fonts.mono)}" font-size="13">${escapeMarkup(name)}</text>`,
    );
    for (const segment of lane?.segments ?? []) {
      const fill = segment.spell === "running" ? p.accent : p.surface;
      const stroke = segment.spell === "running" ? p.accent : p.muted;
      const dash = segment.spell === "waiting" ? ` stroke-dasharray="4 3"` : "";
      parts.push(
        `<rect class="segment ${segment.spell}" x="${x(segment.from)}" y="${y + 8}" width="${Math.max(1, (segment.to - segment.from) * scale)}" height="22" fill="${fill}" stroke="${stroke}"${dash}/>`,
      );
    }
    if (lane?.ended !== undefined) {
      const end = lane.segments.at(-1)?.to ?? 0;
      const colour = lane.ended === "done" ? p.ink : p.stop;
      const mark = lane.ended === "done" ? "✓" : "✕";
      parts.push(
        `<text class="end ${lane.ended}" x="${x(end) + 4}" y="${y + 24}" fill="${colour}" font-family="${escapeMarkup(fonts.text)}" font-size="14">${mark}</text>`,
      );
    }
    parts.push("</g>");
  });
  const now = x(frame?.time ?? 0);
  parts.push(
    `<line class="now" x1="${now}" y1="${PAD}" x2="${now}" y2="${height - 20}" stroke="${p.lamp}" stroke-width="2"/>`,
    `<text x="${now}" y="${height - 6}" fill="${p.muted}" font-family="${escapeMarkup(fonts.mono)}" font-size="12">${(frame?.time ?? 0).toFixed(3)} s</text>`,
    "</svg>",
  );
  return parts.join("");
}

/** P03: one lane per task with its start, waits, resumes, cancellation and end, on the recorded clock. */
export const timeLanesType: Draw = (container, run, stepper) => {
  const model = timeLanes(run);
  const show = (): void => {
    container.innerHTML = laneMarkup(model, stepper.at, themePalette());
  };
  stepper.onChange(show);
  show();
};

import { fonts, type Palette, themePalette } from "../colours";
import type { Draw } from "../draw";
import { escapeMarkup, oneCall, shown } from "../draw";
import type { RecordedRun } from "../recording";

/** Which recorded values the picture reads: the vectors, the query, the distances, the neighbours, the metric, and whose call. */
export interface NeighbourValues {
  vectors: string;
  query: string;
  distances?: string;
  neighbours?: string;
  metric?: string;
  function?: string;
}

/** One stored vector: its id, its numbers, and its recorded distance to the query if there is one. */
export interface Point {
  id: string;
  vector: number[];
  distance: number | undefined;
}

/** The picture after one step, built only from values the run recorded. */
export interface NeighbourFrame {
  points: Point[];
  query: number[] | undefined;
  neighbours: string[];
  metric: string | undefined;
}

function numbers(value: unknown): number[] | undefined {
  return Array.isArray(value) && value.length > 0 && value.every((v) => typeof v === "number")
    ? (value as number[])
    : undefined;
}

/** Stored vectors as a list or an object of id to vector; anything else reads as none. */
function vectorsOf(value: unknown): [string, number[]][] {
  const entries: [string, unknown][] = Array.isArray(value)
    ? value.map((v, n) => [String(n), v])
    : value !== null && typeof value === "object"
      ? Object.entries(value)
      : [];
  return entries.flatMap(([id, v]) => {
    const vector = numbers(v);
    return vector === undefined ? [] : [[id, vector] as [string, number[]]];
  });
}

/** Distances in the same shape as the vectors: a list by position or an object by id. */
function distanceOf(distances: unknown, id: string): number | undefined {
  const value = Array.isArray(distances)
    ? distances[Number(id)]
    : distances !== null && typeof distances === "object"
      ? (distances as Record<string, unknown>)[id]
      : undefined;
  return typeof value === "number" ? value : undefined;
}

/** Works out each step's picture from one call's latest values; a distance is shown only if it was recorded. */
export function neighbourModel(run: RecordedRun, values: NeighbourValues): NeighbourFrame[] {
  const latest = new Map<string, unknown>();
  const { function: named, ...read } = values;
  const names = Object.values(read);
  const inCall = oneCall(run, values.vectors, named);
  return run.steps.map((step) => {
    for (const [name, value] of inCall(step) ? Object.entries(step.values ?? {}) : []) {
      if (names.includes(name)) {
        latest.set(name, value);
      }
    }
    const distances = values.distances === undefined ? undefined : latest.get(values.distances);
    const points = vectorsOf(latest.get(values.vectors)).map(([id, vector]) => ({
      id,
      vector,
      distance: distanceOf(distances, id),
    }));
    const chosen = values.neighbours === undefined ? undefined : latest.get(values.neighbours);
    const metric = values.metric === undefined ? undefined : latest.get(values.metric);
    return {
      points,
      query: numbers(latest.get(values.query)),
      neighbours: Array.isArray(chosen) ? chosen.map((c) => String(c)) : [],
      metric: typeof metric === "string" ? metric : undefined,
    };
  });
}

const SIZE = 360;
const PAD = 28;
const SIDE = 230;

/** The picture's SVG markup at one step: points on their first two numbers, labelled as a projection past two. */
export function neighbourMarkup(frames: NeighbourFrame[], at: number, p: Palette): string {
  const frame = frames[at];
  const width = SIZE + SIDE + PAD * 2;
  const height = SIZE + PAD * 2;
  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="Vector neighbours">`,
    `<rect width="${width}" height="${height}" fill="${p.bg}"/>`,
  ];
  const text = (x: number, y: number, fill: string, body: string): string =>
    `<text x="${x}" y="${y}" fill="${fill}" font-family="${escapeMarkup(fonts.mono)}" font-size="12">${escapeMarkup(body)}</text>`;
  if (frame === undefined || frame.points.length === 0 || frame.query === undefined) {
    parts.push(text(PAD, PAD + 12, p.muted, "no recorded vectors and query yet"), "</svg>");
    return parts.join("");
  }
  const all = [...frame.points.map((pt) => pt.vector), frame.query];
  // Halves keep the span finite even when the values sit near the largest numbers JSON can hold.
  const axis = (list: number[]): ((v: number) => number) => {
    const low = Math.min(...list);
    const half = Math.max(...list) / 2 - low / 2;
    return (v) => (half > 0 ? (v / 2 - low / 2) / half : 0.5);
  };
  const ax = axis(all.map((v) => v[0] ?? 0));
  const ay = axis(all.map((v) => v[1] ?? 0));
  const place = (v: number[]): [number, number] => [PAD + ax(v[0] ?? 0) * SIZE, PAD + SIZE - ay(v[1] ?? 0) * SIZE];
  const [qx, qy] = place(frame.query);
  for (const point of frame.points) {
    const [x, y] = place(point.vector);
    if (!Number.isFinite(x) || !Number.isFinite(y)) {
      continue;
    }
    const near = frame.neighbours.includes(point.id);
    if (near) {
      parts.push(
        `<line class="link" x1="${qx}" y1="${qy}" x2="${x}" y2="${y}" stroke="${p.accent}" stroke-width="2"/>`,
      );
    }
    parts.push(
      `<circle class="point${near ? " neighbour" : ""}" cx="${x}" cy="${y}" r="7" fill="${near ? p.accent : p.surface}" stroke="${p.ink}"/>`,
      text(x + 10, y + 4, p.ink, point.id),
    );
  }
  parts.push(
    `<rect class="query" x="${qx - 7}" y="${qy - 7}" width="14" height="14" fill="${p.lamp}" stroke="${p.ink}"/>`,
    text(qx + 10, qy + 4, p.ink, "query"),
  );
  const dimensions = Math.max(...all.map((v) => v.length));
  const lines = [
    `metric: ${frame.metric ?? "not recorded"}`,
    dimensions > 2 ? `projected: first 2 of ${dimensions} numbers` : `${dimensions} numbers, drawn as recorded`,
    "distance to the query:",
    ...[...frame.points]
      .sort((a, b) => (a.distance ?? Number.POSITIVE_INFINITY) - (b.distance ?? Number.POSITIVE_INFINITY))
      .map(
        (pt) =>
          `${frame.neighbours.includes(pt.id) ? "▶" : " "} ${pt.id}: ${pt.distance === undefined ? "not recorded" : shown(pt.distance, 12)}`,
      ),
  ];
  lines.forEach((line, n) => {
    parts.push(text(PAD * 2 + SIZE, PAD + 12 + n * 18, n === 1 && dimensions > 2 ? p.stop : p.muted, line));
  });
  parts.push("</svg>");
  return parts.join("");
}

/** P19: stored vectors and a query, with the recorded distances and the neighbours chosen under the recorded metric. */
export const vectorNeighbours: Draw = (container, run, stepper, entry) => {
  const v = entry.values ?? {};
  const frames = neighbourModel(run, {
    vectors: v.vectors ?? "vectors",
    query: v.query ?? "query",
    ...(v.distances === undefined ? {} : { distances: v.distances }),
    ...(v.neighbours === undefined ? {} : { neighbours: v.neighbours }),
    ...(v.metric === undefined ? {} : { metric: v.metric }),
    ...(entry.function === undefined ? {} : { function: entry.function }),
  });
  const show = (): void => {
    container.innerHTML = neighbourMarkup(frames, stepper.at, themePalette());
  };
  stepper.onChange(show);
  show();
};

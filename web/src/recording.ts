// Generated from schemas/recording.schema.json by npm run types; do not edit.

/** One recorded run of lesson code, with every input that made it. */
export interface RecordedRun {
  code_file: string;
  code_hash: string;
  entry: string;
  exit_code: number;
  image_digest: string;
  output: string;
  recording_id: string;
  schema: number;
  steps: Step[];
  truncated: boolean;
}

/** What happened at one step of a run, as the recorder saw it; suspend is a pause at a yield or await, unwind an exit by exception. */
export type Event =
  | "call"
  | "line"
  | "return"
  | "exception"
  | "suspend"
  | "resume"
  | "unwind"
  | "task_start"
  | "task_wait"
  | "task_resume"
  | "task_end";

/** One step of a run: the event, where it happened, and the values seen there. */
export interface Step {
  /** The call the step belongs to, numbered from 1 in the order calls start; a resumed call keeps its number. */
  call?: number | null;
  event: Event;
  exception?: string | null;
  /** The step's file, relative to the entry script's folder. */
  file?: string | null;
  /** The function's qualified name, such as Breaker.call. */
  function: string;
  line: number;
  /** The value a return step hands back; absent when it was None. */
  returned?: unknown;
  /** The async task's name, on steps inside a task. */
  task?: string | null;
  /** The async task's number, which tells apart tasks with one name. */
  task_id?: number | null;
  /** Seconds since the run started. */
  time?: number | null;
  values?: Record<string, unknown>;
}

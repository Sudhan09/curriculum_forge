import type { RecordedRun, Step } from "../src/recording";

/** A small hand-made recorded run with these steps. */
export function run(steps: Step[]): RecordedRun {
  return {
    schema: 1,
    recording_id: "a".repeat(64),
    code_file: "main.py",
    code_hash: "b".repeat(64),
    entry: "main.py",
    image_digest: "sha256:c",
    steps,
    output: "",
    exit_code: 0,
    truncated: false,
  };
}

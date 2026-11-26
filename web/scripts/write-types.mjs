// Writes src/recording.ts from the recording schema.
import { readFileSync, writeFileSync } from "node:fs";
import { recordingTypes } from "./recording-types.ts";

const schema = JSON.parse(readFileSync(new URL("../../schemas/recording.schema.json", import.meta.url), "utf8"));
writeFileSync(new URL("../src/recording.ts", import.meta.url), recordingTypes(schema));

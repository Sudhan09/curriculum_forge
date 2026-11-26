/// <reference types="vite/client" />
import { expect, it } from "vitest";
import schema from "../../schemas/recording.schema.json";
import { recordingTypes } from "../scripts/recording-types";
import committed from "../src/recording.ts?raw";

it("the recording types match the schema; run npm run types after the schema changes", () => {
  expect(recordingTypes(schema)).toBe(committed);
});

it("the generator stops on a keyword it does not know", () => {
  expect(() => recordingTypes({ ...schema, oneOf: [] } as never)).toThrow("does not know the keyword oneOf");
});

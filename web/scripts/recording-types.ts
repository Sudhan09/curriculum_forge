/** The part of JSON Schema the recording schema uses; anything else stops the generator. */
export interface Schema {
  $schema?: string;
  title?: string;
  description?: string;
  type?: string | string[];
  format?: string;
  minimum?: number;
  enum?: string[];
  $ref?: string;
  items?: Schema;
  properties?: Record<string, Schema>;
  required?: string[];
  additionalProperties?: boolean;
  $defs?: Record<string, Schema>;
}

const KNOWN = new Set([
  "$schema",
  "title",
  "description",
  "type",
  "format",
  "minimum",
  "enum",
  "$ref",
  "items",
  "properties",
  "required",
  "additionalProperties",
  "$defs",
]);

const WIDTH = 120;

function known(schema: Schema, where: string): void {
  for (const key of Object.keys(schema)) {
    if (!KNOWN.has(key)) {
      throw new Error(`${where}: the generator does not know the keyword ${key}`);
    }
  }
}

function single(name: string, schema: Schema, where: string): string {
  switch (name) {
    case "string":
      return "string";
    case "integer":
    case "number":
      return "number";
    case "boolean":
      return "boolean";
    case "null":
      return "null";
    case "array": {
      const item = typeOf(schema.items ?? {}, `${where}[]`);
      return item.includes(" | ") ? `(${item})[]` : `${item}[]`;
    }
    case "object":
      if (schema.properties === undefined && schema.additionalProperties === true) {
        return "Record<string, unknown>";
      }
      throw new Error(`${where}: a nested object needs its own definition`);
    default:
      throw new Error(`${where}: the generator does not know the type ${name}`);
  }
}

function typeOf(schema: Schema, where: string): string {
  known(schema, where);
  if (schema.$ref !== undefined) {
    return schema.$ref.replace("#/$defs/", "");
  }
  if (schema.enum !== undefined) {
    return schema.enum.map((value) => JSON.stringify(value)).join(" | ");
  }
  if (schema.type === undefined) {
    return "unknown";
  }
  const names = Array.isArray(schema.type) ? schema.type : [schema.type];
  return names.map((name) => single(name, schema, where)).join(" | ");
}

function comment(text: string | undefined, indent: string): string[] {
  return text === undefined ? [] : [`${indent}/** ${text} */`];
}

function definition(name: string, schema: Schema): string[] {
  known(schema, name);
  const lines = comment(schema.description, "");
  if (schema.properties === undefined) {
    const members = typeOf(schema, name).split(" | ");
    const oneLine = `export type ${name} = ${members.join(" | ")};`;
    if (oneLine.length <= WIDTH) {
      return [...lines, oneLine];
    }
    return [
      ...lines,
      `export type ${name} =`,
      ...members.map((m, n) => `  | ${m}${n === members.length - 1 ? ";" : ""}`),
    ];
  }
  const required = new Set(schema.required ?? []);
  lines.push(`export interface ${name} {`);
  for (const [field, property] of Object.entries(schema.properties)) {
    lines.push(...comment(property.description, "  "));
    const optional = required.has(field) ? "" : "?";
    lines.push(`  ${field}${optional}: ${typeOf(property, `${name}.${field}`)};`);
  }
  lines.push("}");
  return lines;
}

/** The TypeScript types of a recorded run, generated from its JSON Schema. */
export function recordingTypes(schema: Schema): string {
  const blocks = [definition(schema.title ?? "RecordedRun", schema)];
  for (const [name, def] of Object.entries(schema.$defs ?? {})) {
    blocks.push(definition(name, def));
  }
  const head = "// Generated from schemas/recording.schema.json by npm run types; do not edit.";
  return `${[head, ...blocks.map((block) => block.join("\n"))].join("\n\n")}\n`;
}

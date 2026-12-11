# Plan: Fill Test attributes from the schema

CQR-258. Planned 2026-12-11. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** small, about 3 hours. Two pure functions with a Vitest table, one input
component on the flag page, and one HTTP test. No server change.

## What changes

| Area             | Today                                  | After this cycle                                                              |
|------------------|----------------------------------------|-------------------------------------------------------------------------------|
| Test attributes  | A JSON textarea                        | With a schema: a typed field per attribute, and "Edit as JSON" for other keys |
| Without a schema | A JSON textarea                        | The same                                                                      |
| Server           | Takes `attributes` as a JSON object    | The same                                                                      |

The flag page already gets `attributes`, the schema, from CQR-257, which needed it
for the stray attribute note. `src/http/handlers/flags.rs` and its test in
`tests/flags.rs` are done.

## Approach

### 1. `resources/js/lib/test-attributes.ts`

```ts
export type TestFields = Record<string, string>;

export function attributesFromFields(schema: Attribute[], fields: TestFields): Record<string, string | number | boolean>;
export function fieldsFromAttributes(schema: Attribute[], attributes: Record<string, unknown>): { fields: TestFields; left: Record<string, unknown> };
```

- `attributesFromFields` walks the schema in order and trims each field. An empty
  field is left out. A string or enum sends its text, a number its `Number` when
  finite, a boolean `true` or `false`. A number or boolean field holding anything else
  is left out too, since its input can't produce it.
- `fieldsFromAttributes` turns a JSON object back into fields. A declared key takes a
  value its field can show: a string, number or boolean for a string; a number, or text
  that reads as one, for a number; `true` or `false`, or their text, for a boolean; one
  of its values for an enum. Every other key, and a declared key whose value its field
  can't show, stays in `left`, in order.

### 2. The input

A new `components/test-attributes-input.tsx`, `TestAttributesInput({ attributes,
error })`, inside `TestAttributes`' form:

- With an empty schema it is v1's uncontrolled textarea named `attributes`, untouched.
- With a schema it holds `fields`, `left`, the JSON `text` and the `mode`, in state
  that the page's kept state carries through the redirect. Two tabs, "Fields" and
  "Edit as JSON", styled like the page's revision tabs.
- **Fields:** a grid, one column and two from `sm`, one `Field` per attribute: the key
  in monospace and its type in grey as the label, its description under it, and the
  input. A string is a text input, a number `type="number"` with `step="any"`, a
  boolean a select of "Not set", `true` and `false`, an enum a select of "Not set" and
  its values. A hidden `attributes` input carries
  `JSON.stringify(attributesFromFields(...))`. With keys in `left`, a line under the
  grid: "Left in the JSON: `plan_tier`. Edit as JSON to send them."
- **Edit as JSON:** the textarea named `attributes`, filled on switching with the
  fields' object plus `left`, pretty-printed. Switching back parses it: an object goes
  through `fieldsFromAttributes`; anything else keeps the fields and says "That isn't
  a JSON object, so the fields kept their values."
- The server's error shows under whichever input is open.
- The section's text says to fill in the fields when there's a schema, and keeps v1's
  wording otherwise.

### 3. Test

`tests/evaluations.rs`: typed attributes, as the fields send them, evaluate like text:
a rule on `age` at least 18 and `beta` equals `true` serves a user sent as
`{"age": 30, "beta": true}` and not one sent as `{"age": 12, "beta": true}`. It passes
already, since evaluation reads every value as text; it guards that.

Vitest, `test-attributes.test.ts`: `attributesFromFields` per type, with empty and
blank fields left out, a number's decimals and a bad number left out; and
`fieldsFromAttributes` per type, with undeclared keys, an enum value outside its list
and an object value left over.

## Risks

- **Kept state and a controlled textarea.** v1's comment says kept state keeps the
  uncontrolled textarea's text through the redirect. With a schema the text is React
  state, which `preserveState` also keeps; if it doesn't, the state moves up to the
  page.
- **`type="number"` reports an empty value for text it can't read**, so a half-typed
  number is left out without a word. The browser marks the input invalid, which is
  enough for a test form.

## Out of scope

- Remembering the test attributes across visits.
- Fields for archived attributes: they can still go in the JSON.
- The server, evaluation, the payload and the SDK: unchanged.

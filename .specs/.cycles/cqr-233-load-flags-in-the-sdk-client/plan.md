# Plan: Load flags in the SDK client

CQR-233. Planned 2026-12-06. The brief and its decisions are in
[`request.md`](./request.md).

**Size:** medium, about 3 hours. A small client around CQR-231's `evaluate`, and a
snippet on the connection page.

## What changes

| Area      | Today                                          | After this cycle                                                        |
|-----------|------------------------------------------------|-------------------------------------------------------------------------|
| SDK       | `evaluate` and `bucket` on a payload you bring | Plus `createClient`: `load`, `refresh`, `evaluate`, `getValue`, `isOn`  |
| Page      | Key and endpoint                               | Plus "Use it in your app", the snippet with this key and `APP_URL`, and Copy |
| Handler   | `connection` and `endpoint` props              | Plus `app_url`, `laravel::config().app.url`                             |

## Approach

### 1. The client

`sdk/src/client.ts`:

```ts
export type ClientOptions = { apiHost: string; clientKey: string; fetch?: typeof fetch };

/** `unknown` is the SDK's own: a key the payload doesn't have, or no payload yet. */
export type ClientEvaluation = Evaluation | { value: null; reason: 'unknown' };

export type Client = {
    load(): Promise<void>;
    refresh(): Promise<void>;
    evaluate(key: string, attributes?: Attributes): ClientEvaluation;
    getValue(key: string, attributes: Attributes, fallback: Json): Json;
    isOn(key: string, attributes?: Attributes): boolean;
};

export function createClient(options: ClientOptions): Client { .. }
```

- The URL is `{apiHost}/api/sdk/{clientKey}`, with trailing slashes trimmed from
  `apiHost` and the key passed through `encodeURIComponent`.
- `load` and `refresh` share one function: fetch, reject with an `Error` naming the
  status when it isn't 2xx, parse, and only then replace the payload. A network error
  rejects as `fetch` does. Either way the last good payload stays.
- The `fetch` option, or `globalThis.fetch` read when `load` runs, is called as a plain
  function: called as a method of the options object, browsers' `fetch` throws
  "Illegal invocation". With neither, `load` rejects.
- `evaluate` reads `payload.features` with `Object.hasOwn`, so `toString` is an
  unknown key, not a function from the prototype. Found flags go to CQR-231's
  `evaluate`.
- `getValue` returns `fallback` when the value is `null`. `isOn` is
  `getValue(key, attributes, false) === true`.
- `sdk/src/index.ts` exports `createClient` and the three types. `package.json`'s
  description gains the fetching.

### 2. The snippet

- `sdk_connections::show` adds `app_url: laravel::config().app.url` beside
  `endpoint`. The ticket asks for the URL from config, so the snippet shows the
  public address even when an admin reaches the page another way.
- `resources/js/lib/sdk-snippet.ts`: `sdkSnippet(appUrl, clientKey)` returns the
  snippet text: the import, `createClient` with both values, `await flags.load()`, and
  `flags.isOn('flag-key', { id: user.id })`. A placeholder flag key, since the page
  isn't about one flag.
- `SdkConnections/Show.tsx`: a section after the description list, as `Flags/Show`
  lays out its sections: `Subheading` "Use it in your app" with `CopyButton` beside
  it, a `Text` saying to install the SDK from the repository's `sdk/` folder, and the
  snippet in a `pre`, monospace, on a zinc panel with a ring, light and dark.

### 3. Tests

`sdk/src/client.test.ts`, with a fake `fetch` that records URLs and serves
`tests/fixtures/sdk-payload.json`:

| Test                                        | Checks                                                                 |
|---------------------------------------------|------------------------------------------------------------------------|
| `load` requests the endpoint                | `https://flags.example.com/` (trailing slash) gives one request to `https://flags.example.com/api/sdk/sdk-…` |
| Loaded flags evaluate as the port does      | Every flag of the fixture, for a few attribute sets, equals `evaluate(flag, attributes)`; and `checkout-redesign` for `{country: "BR"}` is rule 4, `true` |
| Checks make no request                      | After `load`, `evaluate`, `getValue` and `isOn` leave the request count at one |
| A failed `refresh` keeps the payload        | A 500, then a network error: both reject, and `checkout-redesign` still evaluates |
| Unknown keys and calls before `load`        | `nope`, `toString`, and any key before `load` resolves: `unknown`      |
| `getValue` falls back for off and unknown   | `welcome-message` (off) and `nope` give the fallback; `max-upload-mb` gives `25` |
| `isOn` is true only for `true`              | A flag serving `"true"` or `1` isn't on; `checkout-redesign` for BR is |
| The global `fetch` is used without one      | `vi.stubGlobal('fetch', ..)`, then `load` uses it                       |

`resources/js/lib/sdk-snippet.test.ts`: the snippet holds the URL and the key, and
starts with the import. `tests/sdk_connections.rs`: the page's `app_url` prop is
`laravel::config().app.url`.

### 4. Browser check

On `localhost:8000`: build the SDK, then a Node script with the seeded "Example web
app" key evaluates `checkout-redesign` for `{"country": "BR", "id": "u_1"}` and a
second attribute set; "Test attributes" on the flag page, `development` row, shows the
same values and reasons. The connection page shows the snippet with the key and
`http://localhost:8000`, light and dark, and Copy writes it (clipboard stubbed).

## Risks

- **`typeof fetch` in the SDK's types.** It comes from the `DOM` lib the SDK's
  `tsconfig.json` already loads, so apps compiling the declarations need `DOM` or Node's
  types too. If that's a problem, `ClientOptions.fetch` gets a minimal signature of its
  own.
- **`vi` from `vite-plus/test`.** If `stubGlobal` isn't there, the test sets and
  restores `globalThis.fetch` by hand.

## Known gaps this cycle leaves

- No polling, retries or push: an app sees changes when it calls `refresh()`
  (feature 11).
- The SDK isn't on npm, so the snippet's import needs the package installed from the
  repository's `sdk/` folder or a packed tarball, as the page says.

## As-built notes

1. **A failed first `load` has a test too.** Beyond approach 3's table: a 404 on the
   first `load` rejects with the status, and every key stays `unknown`.
2. **The fake `fetch` reads its URL by type.** `vp check` denies `String(input)` on
   `RequestInfo | URL` (`no-base-to-string`), so the test takes the string, `URL.href`
   or `Request.url`.
3. **The browser check used four users.** Besides `BR`/`u_1` (rule 1) and `US`/`u_1`
   (rule 2), `US`/`u_8121` (bucket 102, rule 2) and `US`/`u_1842` (bucket 5000, outside
   both rollouts, the default) cover each way `checkout-redesign` can go in
   `development`.

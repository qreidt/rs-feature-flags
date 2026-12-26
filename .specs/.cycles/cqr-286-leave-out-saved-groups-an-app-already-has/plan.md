# Plan: Leave out saved groups an app already has

See [`request.md`](./request.md) for the brief and [`tasks.md`](./tasks.md) for the steps.

**Size:** medium. The server and the SDK change once each, and the load tests learn to act like the new
SDK.

| | Today | After |
|---|---|---|
| First load | Flags and groups | The same, in one request |
| A flag changed | Flags and groups | Flags |
| A group changed | Flags and groups | The same, in one request |
| SDK 0.3.1 and older | Flags and groups | The same |

## The request

```
GET /api/sdk/{client_key}                  flags and groups
GET /api/sdk/{client_key}?groups={version} flags, if the groups are still at that version
                                           flags and groups, if they aren't
```

The version goes in the query and not in a header. A header of our own would make browsers send a
preflight request before each read from another origin, which is the second trip this avoids. A query
also gives each answer its own place in the browser's cache.

`groups` never fails a read. Empty, unknown and old versions all get the full payload.

## The payload

It gains `groups_version`, between `features` and `saved_groups`: the first 16 bytes of the SHA-256 of
the groups' JSON, in hex, as the ETag is. The groups are sorted, and so are their IDs, so the same
groups always give the same version, on every server and after a restart.

The copy without groups has no `saved_groups` at all. An environment whose rules use no group sends
`"saved_groups": {}`, so an app can tell "none" from "keep yours".

## The server

`ServedPayload` holds each copy as plain JSON and as gzip. A build writes both on the blocking thread
it already uses. The second one is about 20 KB compressed, so it adds little to a build.

Both copies carry the ETag of the full one. That's safe on each URL. The ETag stands for the flags and
the groups together, so it also settles whether the groups are at the version in the query.
The stream announces that ETag, and doesn't change.

Redis keeps the full gzip copy only. A server that takes it from there writes the small copy from it.
The key gets a new name, as its comment asks of a release that changes the JSON.

## The SDK

- `update` reads the version of the groups it holds, and adds it to the URL. On a first load it holds
  none, so the URL is today's.
- An answer without `saved_groups` that names a `groups_version` gets the groups the client held when it
  asked, not the ones it holds when the answer comes. Two reads at once could otherwise mix them.
- If that version isn't the one it asked with, the read fails and the client keeps what it has. The
  server never does that, but a CDN that ignores query strings could.
- Flags and groups change in one assignment, so no check sees half of a change.
- Listeners hear only of real changes. The client compares the text of two answers today, and the two
  copies differ in text. It will compare the flags and `groups_version` instead.
- A server that doesn't know `groups` names no version, so the client never sends one.

This is SDK 0.4.0. Its interface stays the same.

## Tests

- `tests/sdk_payloads.rs`: the current version gets the flags alone, plain and compressed, with the
  same ETag. A missing, empty or old version gets everything. A change to a flag keeps the version, and
  a change to a group moves it. A 304 works with `groups` too.
- `tests/concurrency.rs`: a second server that took the payload from Redis sends the same bytes for both
  copies.
- `sdk/src/client.test.ts`: the requests and the flags after each kind of change, a failed read, two
  reads at once, an older server, and an answer that names other groups.
- By hand: SDK 0.3.1, from `main`, evaluates the new fixture as it did the old one.

## Load tests

- Readers that hold an ETag also hold the groups, so `load.js` sends their version. The 10% without an
  ETag are first loads, and ask for everything. Against today's server the script finds no version and
  sends none, so the same script measures before and after.
- `--uuids` gives the group 10,000 UUIDs, the case the ticket is about.
- `payloads` and `publish-storm` print what one app downloads on a first load and after a change to a
  flag.

Four large runs of `--only payloads,publish-storm`: before and after, with each kind of ID.

## Docs

- `architecture.md`: the payload, the SDK, the Redis key, the test counts and the known gap.
- `product.md`: what an app downloads. `tests/load/README.md`: `--uuids`.
- `.specs/README.md`, `roadmap.md` and `.cycles/README.md`: this cycle, and #87 as merged.

## Answers to the open points

- **a. Group IDs in browsers.** They stay readable, as they are today. This cycle makes that neither
  better nor worse. Hiding them means that the server checks group rules for browsers, which would be
  a ticket of its own.

## Risks

- **A page that reloads after a change downloads the IDs again.** The SDK keeps the groups only in
  memory. The ticket accepts this.
- **A change to a group sends the flags again,** about 20 KB.
- **Memory.** Each payload in use has one more copy, about 0.6 MB with 1,000 flags.
- **While a deploy runs,** old and new servers give the same payload different ETags. That's so in every
  release that changes the JSON.

## As-built deltas

- **The copy without groups is smaller than planned,** 15 KB compressed instead of 20.
- **A server hashes the groups in the same step that compresses,** on the blocking thread. Writing
  10,000 IDs as JSON to hash them would otherwise hold up requests.
- **An answer that names other groups than the client's fails the read** with an error of its own.

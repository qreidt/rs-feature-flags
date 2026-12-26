# Load tests

These run a release build of the app in Podman with fixed CPU and memory, put it under load, and print a pass or fail line for each limit. `cargo test` and CI don't run them.

You need Podman, with its machine started, and Node 22 or newer.

```shell
node tests/load/run.mjs --smoke   # every scenario at a tiny rate, to check that the scripts work
node tests/load/run.mjs           # the full load
```

`--size small` and `--size medium` run the same scenarios with less:

| Size | Flags | Payload reads a second | Evaluations a second | Open streams |
|---|---|---|---|---|
| `small` | 100 | 100 | 20 | 200 |
| `medium` | 300 | 1,000 | 100 | 1,000 |
| `large`, the default | 1,000 | 5,000 | 500 | 5,000 |

The first run builds the image, which compiles the app from scratch. Later runs only compile what changed, and `--skip-build` uses the image as it is.

Close other heavy programs first. The load generator runs on the same machine as the app, so anything else busy changes the numbers.

## What it starts

| Container | CPU | Memory | Change it with |
|---|---|---|---|
| App | 2 | 1 GiB | `--app-cpus`, `--app-memory` |
| Redis 8, for the cache | 0.5 | 256 MiB | `--redis-cpus`, `--redis-memory` |
| PostgreSQL 18 | 2 | 2 GiB | `--db-cpus`, `--db-memory` |
| Queue worker, 10 jobs at a time | 0.5 | 256 MiB | `--worker-cpus`, `--worker-memory`, `--worker-concurrency` |

k6, the stream clients and the webhook receiver have no limits. Everything shares one Podman network. The `load` seeder fills the database with 1,000 flags in three environments, and the smaller sizes then drop the flags they don't use.

Every container carries the label `rs-feature-flags.load`. A run removes the containers with that label, and their volumes, when it starts and when it ends. It touches no others.

## Scenarios

The loads here are the large size's.

| Name | Load | Passes when |
|---|---|---|
| `payloads` | 5,000 payload reads a second, 90% with an ETag | p95 is at most 100 ms and at most 0.1% fail |
| `evaluations` | 500 evaluations a second | p95 is at most 250 ms and at most 0.1% fail |
| `breaking-point` | Each of those two, at a rate that doubles until a limit fails | Always. It reports the highest rate that held |
| `streams` | 5,000 open streams, then 5 publishes | Every stream opens, and 99% hear of each publish within 5 seconds |
| `publish-storm` | The payload load with a publish every second | At most 0.1% fail, every publish goes live, and no payload is stale 5 seconds after the last one |
| `outage` | Half of what one app held, on two apps. PostgreSQL stops for 10 seconds, then Redis does, then one app restarts | No read fails or takes over a second, p95 is normal within 10 seconds, and the restart loses no request |
| `slow-webhook` | 5 publishes while one of 5 receivers never answers | The other four get every delivery within 30 seconds |

`--only payloads,streams` runs just those. `--payloads 150`, `--evaluations 60` and `--streams 500` change the load, to find what passes. `--uuids` fills the saved group with UUIDs instead of IDs like `user-1`, which makes a full payload about five times as large. `--soak` adds 15 minutes at half the load, to see whether memory keeps growing.

Payload reads ask for gzip, as browsers and Node do. The 90% with an ETag also name the saved groups they have, as the SDK does, and the rest are first loads. `payloads` and `publish-storm` also print how much the clients received, in Gbit/s, and what one app downloads.

A request that the load generator couldn't start on time counts as failed. Without that, an app too slow for the load would look fast on the few requests it took.

From about 9,600 payload reads a second on, k6 itself falls short now and then. `breaking-point` runs each rate for only 12 seconds, so it can stop there while the app still has CPU to spare. Look at the app's `series` in `usage`, or run the rate for a minute with `--only payloads --payloads 12800`.

## Results

Each run writes `target/load/<time>/results.json`, with:

- `limits`: the CPU and memory limits, read inside the containers
- `checks`: each measured value, its limit and whether it passed
- `usage`: each container's average CPU, peak memory, seconds throttled and times killed for memory, and in `series` its CPU and memory every second
- `databaseConnections`: the most open at once
- `slowestQueries`: the eight that took the most time in total

The app's last 500 log lines from each scenario sit next to it, in `<scenario>.log`.

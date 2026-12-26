// Runs the load scenarios against a release build with fixed CPU and memory. See README.md.
import { execFile, spawn } from 'node:child_process';
import { createHash, randomBytes } from 'node:crypto';
import { once } from 'node:events';
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs, promisify } from 'node:util';

import { Admin } from './admin.mjs';

const { values: flags } = parseArgs({
    options: {
        'app-cpus': { type: 'string', default: '2' },
        'app-memory': { type: 'string', default: '1g' },
        'db-cpus': { type: 'string', default: '2' },
        'db-memory': { type: 'string', default: '2g' },
        'redis-cpus': { type: 'string', default: '0.5' },
        'redis-memory': { type: 'string', default: '256m' },
        'worker-cpus': { type: 'string', default: '0.5' },
        'worker-memory': { type: 'string', default: '256m' },
        'worker-concurrency': { type: 'string', default: '10' },
        size: { type: 'string', default: 'large' },
        payloads: { type: 'string' },
        evaluations: { type: 'string' },
        streams: { type: 'string' },
        uuids: { type: 'boolean', default: false },
        only: { type: 'string' },
        smoke: { type: 'boolean', default: false },
        soak: { type: 'boolean', default: false },
        'skip-build': { type: 'boolean', default: false },
    },
});

const sizes = {
    small: { flags: 100, payloads: 100, evaluations: 20, streams: 200 },
    medium: { flags: 300, payloads: 1000, evaluations: 100, streams: 1000 },
    large: { flags: 1000, payloads: 5000, evaluations: 500, streams: 5000 },
};
if (!sizes[flags.size]) {
    throw new Error(`No size is called ${flags.size}. Choose from ${Object.keys(sizes).join(', ')}.`);
}
const profile = flags.smoke
    ? { flags: 1000, payloads: 20, evaluations: 2, streams: 100, publishes: 2, seconds: 10, ceiling: 40 }
    : { ...sizes[flags.size], publishes: 5, seconds: 60, ceiling: 20_000 };
for (const load of ['payloads', 'evaluations', 'streams']) {
    profile[load] = Number(flags[load] ?? profile[load]);
}
const limits = {
    payloads: { p95: 100, failed: 0.001 },
    evaluations: { p95: 250, failed: 0.001 },
};

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../..');
const image = 'localhost/rs-feature-flags-load';
const label = 'rs-feature-flags.load';
const network = 'rs-ff-load';
const name = (service) => `rs-ff-load-${service}`;
// In production the app answers only for its `APP_URL` host and that host's subdomains.
const host = (service) => `${service}.localhost`;
// The seeded admin, with the factory's password.
const admin = { email: 'test@example.com', password: 'password' };
const databasePassword = randomBytes(16).toString('hex');
const apiKeys = Array.from({ length: 10 }, () => `sk_${randomBytes(20).toString('hex')}`);

const run = promisify(execFile);
async function podman(...args) {
    const { stdout } = await run('podman', args, { maxBuffer: 256 * 1024 * 1024 });

    return stdout.trim();
}

const sql = (query) => podman('exec', name('db'), 'psql', '-U', 'postgres', '-d', 'load', '-qAtc', query);

function start(service, { cpus, memory, env = {}, ports = [], options = [] }, ...command) {
    return podman(
        'run',
        '--detach',
        '--name',
        name(service),
        '--hostname',
        service,
        '--network',
        network,
        '--network-alias',
        service,
        '--network-alias',
        host(service),
        '--label',
        label,
        '--ulimit',
        'nofile=65536:65536',
        ...(cpus ? ['--cpus', cpus] : []),
        // No swap, so running out of memory shows as it would on a small server.
        ...(memory ? ['--memory', memory, '--memory-swap', memory] : []),
        ...Object.entries(env).flatMap(([key, value]) => ['--env', `${key}=${value}`]),
        ...ports.flatMap((port) => ['--publish', `127.0.0.1::${port}`]),
        ...options,
        ...command,
    );
}

const appEnv = {
    APP_NAME: 'RS Feature Flags',
    APP_ENV: 'production',
    APP_DEBUG: 'false',
    APP_KEY: `base64:${randomBytes(32).toString('base64')}`,
    APP_URL: 'http://localhost:8000',
    DB_CONNECTION: 'postgres',
    DATABASE_URL: `postgres://postgres:${databasePassword}@db/load`,
    SESSION_DRIVER: 'database',
    CACHE_STORE: 'redis',
    REDIS_URL: 'redis://redis:6379',
    QUEUE_CONNECTION: 'database',
    BCRYPT_ROUNDS: '12',
    BROADCAST_CONNECTION: 'log',
    MAIL_MAILER: 'log',
    LOG_CHANNEL: 'stderr',
    LOG_LEVEL: 'info',
    INERTIA_SSR: 'false',
    SERVER_HOST: '0.0.0.0',
    SERVER_PORT: '8000',
};
const appLimits = { cpus: flags['app-cpus'], memory: flags['app-memory'] };

/** The published address of a service's port on this machine. */
async function address(service, port) {
    const [first] = (await podman('port', name(service), String(port))).split('\n');

    return first.trim().replace(/^.*:/, 'http://localhost:');
}

async function startApp(service) {
    // The loop restarts the server when it exits, as a process manager does.
    await start(
        service,
        { ...appLimits, env: appEnv, ports: [8000] },
        image,
        'sh',
        '-c',
        'while true; do server; echo "the server exited with $?" >&2; sleep 1; done',
    );
    await isUp(service);
}

async function isUp(service) {
    const url = await address(service, 8000);
    for (let attempt = 0; attempt < 120; attempt += 1) {
        const up = await fetch(`${url}/up`, { signal: AbortSignal.timeout(5000) }).catch(() => null);
        if (up?.ok) {
            return url;
        }
        await sleep(500);
    }
    throw new Error(`${service} never answered /up`);
}

async function cleanUp() {
    const containers = await podman('ps', '--all', '--quiet', '--filter', `label=${label}`);
    if (containers) {
        await podman('rm', '--force', '--volumes', '--time', '2', ...containers.split(/\s+/));
    }
    await podman('network', 'rm', '--force', network);
}

let clientKeys;

async function prepare() {
    if (!flags['skip-build']) {
        console.log('Building the release image');
        const ignore = path.join(here, '.containerignore');
        await podman(
            'build',
            '--quiet',
            '--ignorefile',
            ignore,
            '-f',
            path.join(here, 'Containerfile'),
            '-t',
            image,
            root,
        );
    }
    await cleanUp();
    await podman('network', 'create', '--label', label, network);
    console.log('Starting the database, Redis, the app, the worker and the webhook receiver');
    await start(
        'redis',
        { cpus: flags['redis-cpus'], memory: flags['redis-memory'] },
        'docker.io/library/redis:8-alpine',
        'redis-server',
        '--save',
        '',
    );
    await start(
        'db',
        {
            cpus: flags['db-cpus'],
            memory: flags['db-memory'],
            env: { POSTGRES_PASSWORD: databasePassword, POSTGRES_DB: 'load' },
            options: ['--shm-size', '256m'],
        },
        'docker.io/library/postgres:18-alpine',
        '-c',
        'shared_preload_libraries=pg_stat_statements',
    );
    // The image starts a temporary server first, which only listens on its socket.
    for (let ready = false; !ready; await sleep(500)) {
        ready = await podman('exec', name('db'), 'pg_isready', '-h', '127.0.0.1', '-U', 'postgres').then(
            () => true,
            () => false,
        );
    }
    await sql('CREATE EXTENSION pg_stat_statements');

    const once = ['run', '--rm', '--network', network, '--label', label];
    const env = Object.entries(appEnv).flatMap(([key, value]) => ['--env', `${key}=${value}`]);
    await podman(...once, ...env, image, 'server', 'migrate', '--force');
    await podman(...once, ...env, image, 'server', 'db:seed', 'load', '--force');
    const rows = apiKeys.map((secret) => {
        const hash = createHash('sha256').update(secret).digest('hex');

        return `((SELECT id FROM environments WHERE key = 'production'), 'Load key', '${secret.slice(0, 8)}', '${hash}', now(), now())`;
    });
    await sql(
        `INSERT INTO api_keys (environment_id, name, prefix, secret_hash, created_at, updated_at) VALUES ${rows.join(', ')}`,
    );
    // The seeder makes 1,000. `load-published` counts as one of those that stay.
    await sql(`DELETE FROM flags WHERE key ~ '^load-[0-9]+$' AND substr(key, 6)::int >= ${profile.flags}`);
    if (flags.uuids) {
        await sql(
            "UPDATE saved_groups SET ids = (SELECT jsonb_agg(gen_random_uuid()) FROM generate_series(1, 10000)) WHERE key = 'load-testers'",
        );
    }
    await sql('VACUUM (FULL, ANALYZE)');
    const seeded = Number(await sql('SELECT count(*) FROM flags'));
    if (seeded !== profile.flags) {
        throw new Error(`The database holds ${seeded} flags, not ${profile.flags}.`);
    }
    clientKeys = (await sql('SELECT client_key FROM sdk_connections ORDER BY id')).split(/\s+/);

    await start(
        'receiver',
        { ports: [9100], options: ['--volume', `${here}:/load:ro`] },
        nodeImage,
        'node',
        '/load/receiver.mjs',
    );
    await startApp('app-1');
    await start(
        'worker',
        { cpus: flags['worker-cpus'], memory: flags['worker-memory'], env: appEnv },
        image,
        'server',
        'queue:work',
        `--concurrency=${flags['worker-concurrency']}`,
    );
}

const nodeImage = 'docker.io/library/node:24-slim';

/** The limits as the kernel holds them, read inside each container. */
async function appliedLimits() {
    const applied = {};
    for (const service of ['app-1', 'db', 'redis', 'worker']) {
        const files = ['/sys/fs/cgroup/cpu.max', '/sys/fs/cgroup/memory.max'];
        const [cpu, memory] = (await podman('exec', name(service), 'cat', ...files)).split('\n');
        const [quota, period] = cpu.split(' ');
        applied[service] = { cpus: Number(quota) / Number(period), memoryMiB: Number(memory) / 1024 / 1024 };
    }

    return applied;
}

/** The number of the flag's open draft, or of the one its next change opens. */
const nextRevision = () =>
    sql(`
        SELECT coalesce(max(number) FILTER (WHERE r.status = 'draft'), max(number) + 1)
        FROM flag_revisions r JOIN flags f ON f.id = r.flag_id WHERE f.key = 'load-published'`);

const published = () =>
    sql(
        "SELECT count(*) FROM flag_revisions r JOIN flags f ON f.id = r.flag_id WHERE f.key = 'load-published' AND r.status = 'published'",
    );

/** Runs k6 at fixed rates and returns its measurements. */
async function k6(rates, seconds, apps = ['app-1']) {
    const env = {
        APPS: apps.map((app) => `http://${host(app)}:8000`).join(','),
        CLIENT_KEYS: clientKeys.join(','),
        API_KEYS: apiKeys.join(','),
        PAYLOAD_RATE: rates.payloads ?? 0,
        EVALUATION_RATE: rates.evaluations ?? 0,
        PUBLISH_RATE: rates.publishes ?? 0,
        DURATION: `${seconds}s`,
        NEXT_REVISION: await nextRevision(),
        ADMIN_EMAIL: admin.email,
        ADMIN_PASSWORD: admin.password,
    };
    const output = await podman(
        'run',
        '--rm',
        '--network',
        network,
        '--label',
        label,
        '--ulimit',
        'nofile=65536:65536',
        // Only so that an overload can't take the whole machine's memory.
        '--memory',
        '6g',
        '--memory-swap',
        '6g',
        '--volume',
        `${here}:/load:ro`,
        ...Object.entries(env).flatMap(([key, value]) => ['--env', `${key}=${value}`]),
        'docker.io/grafana/k6:2.4.0',
        'run',
        '--quiet',
        '--log-output=none',
        '/load/load.js',
    );

    return JSON.parse(output);
}

/** One kind of request against its limits, counting the ones k6 couldn't start as failed. */
function judge(kind, measured, rate, seconds) {
    const expected = rate * seconds;
    const done = measured[`${kind}_done`]?.count ?? 0;
    const failed = measured[`${kind}_failed`]?.passes ?? 0;
    const share = Math.max(0, expected - done + failed) / expected;
    const p95 = measured[`${kind}_ms`]?.['p(95)'] ?? Infinity;
    const limit = limits[kind];

    return [
        check(`${kind} p95`, p95, limit.p95, 'ms'),
        // One late request at the end of a run isn't a failure.
        check(`${kind} failed or never sent`, share <= 1 / expected ? 0 : share * 100, limit.failed * 100, '%'),
    ];
}

/** What came back, since a rate the app can't keep up with mostly shows as requests never sent. */
function answered(kind, measured, rate, seconds) {
    const failed = Object.entries(measured)
        .filter(([metric, { count }]) => metric.startsWith('failed_') && count > 0)
        .map(([metric, { count }]) => `${count} ${metric.replace('failed_', '').replaceAll('_', ' ')}`);
    const good = (measured[`${kind}_done`]?.count ?? 0) - (measured[`${kind}_failed`]?.passes ?? 0);

    return `answered ${Math.round(good / seconds)} of ${rate} ${kind} a second, ${failed.join(', ') || 'no errors'}`;
}

/** What the clients received, bodies and headers. */
const bandwidth = (measured, seconds) => `${((measured.data_received.count * 8) / seconds / 1e9).toFixed(2)} Gbit/s`;

/** What one app downloads on its first load, and after a change to a flag, compressed. */
async function downloads() {
    const url = `${await address('app-1', 8000)}/api/sdk/${clientKeys[0]}`;
    const read = async (query) => {
        const response = await fetch(`${url}${query}`);
        const { groups_version: groups } = await response.json();

        return { groups, kilobytes: Math.round(Number(response.headers.get('content-length')) / 1024) };
    };
    const first = await read('');
    const next = await read(first.groups ? `?groups=${first.groups}` : '');

    return `an app downloads ${first.kilobytes} KB first and ${next.kilobytes} KB after a change to a flag`;
}

function check(what, value, limit, unit) {
    return { what, value: Math.round(value * 100) / 100, limit, unit, passed: value <= limit };
}

/** Reads a container's CPU and memory every second, in one loop inside it, so that measuring adds
 *  next to no load. A paused container gives no samples. */
async function watch(service) {
    const stop = `/tmp/stop-${randomBytes(4).toString('hex')}`;
    const files = ['cpu.stat', 'memory.current', 'memory.events'].map((each) => `/sys/fs/cgroup/${each}`).join(' ');
    const loop = `while [ ! -e ${stop} ]; do cat /proc/uptime ${files}; echo end; sleep 1; done; rm ${stop}`;
    const reading = spawn('podman', ['exec', name(service), 'sh', '-c', loop], { stdio: ['ignore', 'pipe', 'ignore'] });
    const closed = once(reading, 'close');
    const samples = [];
    // The containers' clock against this script's, from the first sample.
    let offset;
    let buffer = '';
    reading.stdout.setEncoding('utf8').on('data', (chunk) => {
        buffer += chunk;
        const blocks = buffer.split('end\n');
        buffer = blocks.pop();
        for (const block of blocks) {
            const uptime = Number(block.match(/^[\d.]+/)[0]) * 1000;
            offset ??= performance.now() - uptime;
            samples.push({
                at: uptime + offset,
                cpu: Number(block.match(/usage_usec (\d+)/)[1]) / 1e6,
                throttled: Number(block.match(/throttled_usec (\d+)/)[1]) / 1e6,
                memory: Number(block.match(/^(\d+)$/m)[1]) / 1024 / 1024,
                killed: Number(block.match(/oom_kill (\d+)/)[1]),
            });
        }
    });
    while (samples.length === 0 && reading.exitCode === null) {
        await sleep(50);
    }

    return {
        samples,
        stop: async () => {
            await podman('exec', name(service), 'touch', stop);
            await closed;
        },
    };
}

/** What a container used, in total and second by second. */
function summarize(samples, began) {
    const [first, last] = [samples[0], samples.at(-1)];
    const cpus = (from, to) => Math.round(((to.cpu - from.cpu) / ((to.at - from.at) / 1000)) * 100) / 100;

    return {
        averageCpus: cpus(first, last),
        throttledSeconds: Math.round(last.throttled - first.throttled),
        peakMemoryMiB: Math.round(Math.max(...samples.map((each) => each.memory))),
        memoryKills: last.killed - first.killed,
        series: samples.slice(1).map((each, index) => ({
            second: Math.round((each.at - began) / 100) / 10,
            cpus: cpus(samples[index], each),
            memoryMiB: Math.round(each.memory),
            memoryKills: each.killed - samples[index].killed,
        })),
    };
}

/** Samples what the containers use while `work` runs. */
async function measuring(work) {
    await sql('SELECT pg_stat_statements_reset()');
    const services = (await podman('ps', '--filter', `label=${label}`, '--format', '{{.Names}}'))
        .split(/\s+/)
        .map((each) => each.replace('rs-ff-load-', ''))
        .filter((service) => /^(app|db|redis|worker)/.test(service));
    const watched = Object.fromEntries(
        await Promise.all(services.map(async (service) => [service, await watch(service)])),
    );
    let connections = 0;
    let done = false;
    const counting = (async () => {
        while (!done) {
            await sql("SELECT count(*) FROM pg_stat_activity WHERE datname = 'load' AND pid <> pg_backend_pid()").then(
                (count) => (connections = Math.max(connections, Number(count))),
                () => {},
            );
            await sleep(3000);
        }
    })();

    const began = performance.now();
    const since = () => Math.round((performance.now() - began) / 100) / 10;
    let outcome;
    try {
        outcome = await work(since);
    } finally {
        done = true;
        await counting;
        await Promise.all(Object.values(watched).map(({ stop }) => stop()));
    }

    const usage = Object.fromEntries(
        Object.entries(watched).map(([service, { samples }]) => [service, summarize(samples, began)]),
    );
    const slowest = await sql(`
        SELECT coalesce(json_agg(q), '[]') FROM (
            SELECT calls, round(mean_exec_time::numeric, 2) AS mean_ms, round(total_exec_time::numeric) AS total_ms,
                left(regexp_replace(query, '\\s+', ' ', 'g'), 200) AS query
            FROM pg_stat_statements WHERE query NOT LIKE '%pg_stat%' ORDER BY total_exec_time DESC LIMIT 8
        ) q`);

    return { ...outcome, usage, databaseConnections: connections, slowestQueries: JSON.parse(slowest) };
}

/** The app logs to stderr, which `podman logs` keeps apart. */
async function appLog() {
    const { stdout, stderr } = await run('podman', ['logs', '--tail', '500', name('app-1')]);

    return stdout + stderr;
}

const signedInAdmin = async () => {
    const client = new Admin(await address('app-1', 8000), { ...admin, revision: Number(await nextRevision()) });
    await client.signIn();

    return client;
};

/** Reads one payload about 20 times a second, so a recovery can be timed. */
function probe(url) {
    const seen = [];
    let stopped = false;
    const probing = (async () => {
        while (!stopped) {
            const at = performance.now();
            const ok = await fetch(`${url}/api/sdk/${clientKeys[0]}`, { signal: AbortSignal.timeout(15_000) })
                .then(async (response) => (await response.arrayBuffer()) && response.ok)
                .catch(() => false);
            seen.push({ at, ms: ok ? performance.now() - at : Infinity });
            await sleep(50);
        }
    })();

    return {
        seen,
        stop: () => {
            stopped = true;

            return probing;
        },
    };
}

const p95 = (times) => times.toSorted((a, b) => a - b)[Math.floor(times.length * 0.95)] ?? Infinity;

/** Reads payloads while a server is paused for 10 seconds. A paused one keeps its connections open and
 *  answers nothing, which is harder on the app than one that refuses them. */
async function stopped(service, rate, apps, since) {
    const probing = probe(await address('app-1', 8000));
    const [measured, times] = await Promise.all([
        k6({ payloads: rate }, 45, apps),
        (async () => {
            await sleep(15_000);
            const [paused, from] = [performance.now(), since()];
            await podman('pause', name(service));
            await sleep(10_000);
            await podman('unpause', name(service));

            return { paused, from, resumed: performance.now(), to: since() };
        })(),
    ]);
    await probing.stop();
    const before = p95(probing.seen.filter(({ at }) => at < times.paused - 500).map(({ ms }) => ms));
    const normal = Math.max(limits.payloads.p95, before * 1.5);
    const after = probing.seen.filter(({ at }) => at >= times.resumed);
    // The first moment from which the next three seconds are normal.
    const back = after.find(({ at }) => {
        const window = after.filter((each) => each.at >= at && each.at < at + 3000);

        return window.length >= 5 && p95(window.map(({ ms }) => ms)) <= normal;
    });
    const recovery = back ? (back.at - times.resumed) / 1000 : Infinity;

    return {
        checks: [
            check(`reads failed with ${service} stopped`, measured.payloads_failed.passes, 0, ''),
            check(`slowest read with ${service} stopped`, measured.payloads_ms.max / 1000, 1, 's'),
            check(`until p95 is normal again after ${service}`, recovery, 10, 's'),
        ],
        stopped: { from: times.from, to: times.to },
        p95Before: before,
        measured,
    };
}

// The highest payload rate that held, once the breaking point is known.
let held;

const scenarios = {
    async payloads() {
        const rate = profile.payloads;
        const measured = await k6({ payloads: rate }, profile.seconds);

        return {
            checks: judge('payloads', measured, rate, profile.seconds),
            note: `${answered('payloads', measured, rate, profile.seconds)}, ${bandwidth(measured, profile.seconds)}; ${await downloads()}`,
            measured,
        };
    },

    async evaluations() {
        const rate = profile.evaluations;
        const measured = await k6({ evaluations: rate }, profile.seconds);

        return {
            checks: judge('evaluations', measured, rate, profile.seconds),
            note: answered('evaluations', measured, rate, profile.seconds),
            measured,
        };
    },

    /** Doubles each rate until a limit fails, then halves the gap three times. */
    async 'breaking-point'(since) {
        const found = {};
        const attempts = [];
        const seconds = flags.smoke ? 5 : 12;
        for (const [kind, first] of [
            ['payloads', flags.smoke ? 10 : 50],
            ['evaluations', flags.smoke ? 1 : 5],
        ]) {
            const holds = async (rate) => {
                const from = since();
                const measured = await k6({ [kind]: rate }, seconds);
                const checks = judge(kind, measured, rate, seconds);
                attempts.push({
                    kind,
                    rate,
                    p95: checks[0].value,
                    failedPercent: checks[1].value,
                    from,
                    to: since(),
                });
                await sleep(2000);

                return checks.every((each) => each.passed);
            };
            let [low, high] = [0, first];
            while (high <= profile.ceiling && (await holds(high))) {
                [low, high] = [high, high * 2];
            }
            for (let step = 0; step < 3 && high - low > 1 && high <= profile.ceiling; step += 1) {
                const middle = Math.round((low + high) / 2);
                [low, high] = (await holds(middle)) ? [middle, high] : [low, middle];
            }
            found[kind] = low;
        }
        held = found.payloads;

        return { checks: [], found, attempts };
    },

    async streams() {
        const env = {
            APP: `http://${host('app-1')}:8000`,
            CLIENT_KEYS: clientKeys.join(','),
            STREAMS: profile.streams,
            PUBLISHES: profile.publishes,
            ADMIN_EMAIL: admin.email,
            ADMIN_PASSWORD: admin.password,
            NEXT_REVISION: await nextRevision(),
        };
        const measured = JSON.parse(
            await podman(
                'run',
                '--rm',
                '--network',
                network,
                '--label',
                label,
                '--ulimit',
                'nofile=65536:65536',
                '--volume',
                `${here}:/load:ro`,
                ...Object.entries(env).flatMap(([key, value]) => ['--env', `${key}=${value}`]),
                nodeImage,
                'node',
                '/load/streams.mjs',
            ),
        );
        const late = measured.publishes.map((publish) => 100 - (publish.within5Seconds / measured.total) * 100);

        return {
            checks: [
                check('streams that never opened', measured.total - measured.opened, 0, ''),
                check('streams told after 5 s, worst publish', Math.max(...late), 1, '%'),
            ],
            measured,
        };
    },

    async 'publish-storm'() {
        const rates = { payloads: profile.payloads, publishes: 1 };
        const publishedBefore = Number(await published());
        const measured = await k6(rates, profile.seconds);
        await sleep(5000);
        const live = await sql("SELECT default_value #>> '{}' FROM flags WHERE key = 'load-published'");
        const url = await address('app-1', 8000);
        const stale = [];
        for (const key of clientKeys) {
            const payload = await (await fetch(`${url}/api/sdk/${key}`)).json();
            if (payload.features['load-published'].default_value !== live) {
                stale.push(key);
            }
        }
        const failed = judge('payloads', measured, rates.payloads, profile.seconds);
        // Counted in the database: a refused form redirects, as a saved one does.
        const wentLive = Number(await published()) - publishedBefore;
        // Signing in takes the first second, so one fewer than planned isn't a failure.
        const planned = profile.seconds - 1;
        const missing = Math.max(0, planned - wentLive);

        return {
            checks: [
                failed[1],
                check('publishes that never went live', (missing / planned) * 100, 0.1, '%'),
                // With no publish there is nothing to be stale.
                ...(wentLive > 0 ? [check('stale payloads 5 s after the last publish', stale.length, 0, '')] : []),
            ],
            note: `${wentLive} publishes went live; ${answered('payloads', measured, rates.payloads, profile.seconds)}, ${bandwidth(measured, profile.seconds)}; ${await downloads()}`,
            measured,
        };
    },

    /** Runs at half of what one app held, so it measures the outages and not the overload. */
    async outage(since) {
        const rate = Math.max(10, Math.min(profile.payloads, Math.floor((held ?? 20) / 2)));
        await startApp('app-2');
        const apps = ['app-1', 'app-2'];
        const database = await stopped('db', rate, apps, since);
        const redis = await stopped('redis', rate, apps, since);

        const [restart] = await Promise.all([
            k6({ payloads: rate }, 25, apps),
            sleep(10_000).then(() => podman('exec', name('app-2'), 'sh', '-c', 'kill -TERM $(pidof server)')),
        ]);
        await podman('rm', '--force', '--time', '2', name('app-2'));

        return {
            checks: [
                ...database.checks,
                ...redis.checks,
                check('requests lost to the restart', restart.payloads_failed.passes, 0, ''),
            ],
            rate,
            database,
            redis,
            restart,
        };
    },

    async 'slow-webhook'() {
        // What the publishes before this one queued goes first.
        for (let waited = 0; waited < 120 && (await sql('SELECT count(*) FROM jobs')) !== '0'; waited += 1) {
            await sleep(1000);
        }
        const receiver = await address('receiver', 9100);
        await fetch(`${receiver}/hang/1`, { method: 'POST' });
        const client = await signedInAdmin();
        const sent = new Set();
        for (let n = 0; n < profile.publishes; n += 1) {
            const { revision } = client;
            await client.publish();
            sent.add(revision);
            await sleep(1000);
        }
        // Three environments each, to the four receivers that answer.
        const expected = profile.publishes * 3 * 4;
        let arrived = [];
        for (let waited = 0; waited < 180 && arrived.length < expected; waited += 1) {
            await sleep(1000);
            const log = await (await fetch(`${receiver}/log`)).json();
            arrived = log.filter((each) => each.receiver !== '1' && sent.has(each.revision));
        }
        await fetch(`${receiver}/recover`, { method: 'POST' });
        const delays = arrived.map(({ seconds }) => seconds);

        return {
            checks: [
                check('deliveries that never came', expected - arrived.length, 0, ''),
                check('slowest delivery to a working receiver', Math.max(0, ...delays), 30, 's'),
            ],
        };
    },
};

/** Half the load for 15 minutes, to see whether memory keeps growing. */
async function soak() {
    const minutes = flags.smoke ? 1 : 15;
    const rates = { payloads: profile.payloads / 2, evaluations: profile.evaluations / 2 };
    const measured = await k6(rates, minutes * 60);

    return {
        checks: Object.entries(rates).flatMap(([kind, rate]) => judge(kind, measured, rate, minutes * 60)),
        measured,
    };
}

async function main() {
    const chosen = flags.only ? flags.only.split(',') : Object.keys(scenarios);
    const unknown = chosen.filter((each) => !scenarios[each]);
    if (unknown.length > 0) {
        throw new Error(
            `No scenario is called ${unknown.join(', ')}. Choose from ${Object.keys(scenarios).join(', ')}.`,
        );
    }
    if (flags.soak) {
        scenarios.soak = soak;
        chosen.push('soak');
    }

    await prepare();
    const results = {
        startedAt: new Date().toISOString(),
        flags,
        profile,
        limits: await appliedLimits(),
        scenarios: {},
    };
    const folder = path.join(root, 'target/load', results.startedAt.replace(/[:.]/g, '-'));
    await mkdir(folder, { recursive: true });
    console.log(`Limits, read inside the containers: ${JSON.stringify(results.limits)}\n`);

    for (const scenario of chosen) {
        // A server that died in the last scenario is restarted by its loop; wait for it.
        await isUp('app-1');
        const began = performance.now();
        const outcome = await measuring(scenarios[scenario]).catch((error) => ({
            checks: [{ what: `ran (${error.message.split('\n')[0].slice(0, 200)})`, passed: false }],
        }));
        const seconds = Math.round((performance.now() - began) / 1000);
        results.scenarios[scenario] = { seconds, ...outcome };
        await writeFile(path.join(folder, 'results.json'), JSON.stringify(results, null, 2));
        await writeFile(path.join(folder, `${scenario}.log`), await appLog());

        console.log(`${scenario} (${seconds} s)`);
        for (const { what, value, limit, unit = '', passed } of outcome.checks) {
            console.log(
                `  ${passed ? 'pass' : 'FAIL'}  ${what}${value === undefined ? '' : `: ${value}${unit}, limit ${limit}${unit}`}`,
            );
        }
        if (outcome.note) {
            console.log(`        ${outcome.note}`);
        }
        if (outcome.found) {
            console.log(`  held  ${outcome.found.payloads} payloads/s, ${outcome.found.evaluations} evaluations/s`);
        }
        for (const [service, used] of Object.entries(outcome.usage ?? {})) {
            const kills = used.memoryKills ? `, KILLED FOR MEMORY ${used.memoryKills} times` : '';
            console.log(`        ${service}: ${used.averageCpus} CPUs, ${used.peakMemoryMiB} MiB at peak${kills}`);
        }
        // Lets connections close and the queue drain before the next one.
        await sleep(3000);
    }
    console.log(`\nResults: ${path.join(folder, 'results.json')}`);
}

process.on('SIGINT', () => cleanUp().finally(() => process.exit(130)));
try {
    await main();
} finally {
    await cleanUp();
}

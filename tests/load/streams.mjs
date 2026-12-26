// Holds payload streams open and times how long each publish takes to reach them, since k6 can't
// read server-sent events. Prints its measurements as JSON.
import http from 'node:http';
import { setTimeout as sleep } from 'node:timers/promises';

import { Admin } from './admin.mjs';

const { APP, CLIENT_KEYS, STREAMS, PUBLISHES, ADMIN_EMAIL, ADMIN_PASSWORD, NEXT_REVISION } = process.env;
const keys = CLIENT_KEYS.split(',');
const total = Number(STREAMS);
const streams = [];

function open(key) {
    const stream = { key, events: [], ended: false };
    streams.push(stream);
    const request = http.get(`${APP}/api/sdk/${key}/stream`, { agent: false }, (response) => {
        let buffer = '';
        response.setEncoding('utf8');
        response.on('data', (chunk) => {
            buffer += chunk;
            const events = buffer.split('\n\n');
            buffer = events.pop();
            for (const event of events) {
                const data = event.split('\n').find((line) => line.startsWith('data:'));
                if (data) {
                    stream.events.push({ at: performance.now(), etag: JSON.parse(data.slice(5)).etag });
                }
            }
        });
        response.on('close', () => (stream.ended = true));
    });
    request.on('error', (error) => {
        stream.ended = true;
        stream.error = error.code ?? error.message;
    });
}

async function until(condition, seconds) {
    const deadline = performance.now() + seconds * 1000;
    while (!condition() && performance.now() < deadline) {
        await sleep(50);
    }
}

const percentile = (sorted, share) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))];

const opening = performance.now();
for (let n = 0; n < total; n += 1) {
    open(keys[n % keys.length]);
    // 500 a second, as clients reconnecting after a deploy would.
    if (n % 25 === 24) {
        await sleep(50);
    }
}
const listening = () => streams.filter((stream) => stream.events.length > 0 && !stream.ended);
await until(() => listening().length === total, 120);
const opened = listening().length;
const openedInSeconds = (performance.now() - opening) / 1000;

const admin = new Admin(APP, { email: ADMIN_EMAIL, password: ADMIN_PASSWORD, revision: Number(NEXT_REVISION) });
await admin.signIn();
const publishes = [];
for (let n = 0; n < Number(PUBLISHES); n += 1) {
    const before = performance.now();
    await admin.publish();
    const published = performance.now();
    // Learns what to wait for once the streams have had time to hear of it, so that these reads don't
    // have the app build the payload sooner than it would by itself.
    await sleep(2000);
    const etags = new Map();
    for (const key of keys) {
        const response = await fetch(`${APP}/api/sdk/${key}`, { cache: 'no-cache' });
        await response.arrayBuffer();
        etags.set(key, response.headers.get('etag'));
    }
    const heard = (stream) => stream.events.find((event) => event.at >= before && event.etag === etags.get(stream.key));
    await until(() => streams.every((stream) => stream.ended || heard(stream)), 60);

    const delays = streams
        .map(heard)
        .filter(Boolean)
        .map((event) => Math.max(0, event.at - published) / 1000)
        .sort((a, b) => a - b);
    publishes.push({
        publishSeconds: (published - before) / 1000,
        reached: delays.length,
        within5Seconds: delays.filter((delay) => delay <= 5).length,
        p50: percentile(delays, 0.5),
        p99: percentile(delays, 0.99),
        max: delays.at(-1),
    });
}

const reasons = {};
for (const stream of streams.filter((each) => each.ended)) {
    reasons[stream.error ?? 'closed'] = (reasons[stream.error ?? 'closed'] ?? 0) + 1;
}
console.log(JSON.stringify({ total, opened, openedInSeconds, publishes, ended: reasons }));
process.exit(0);

// Sends payload reads, evaluations and publishes at fixed rates, whichever `run.mjs` asks for. A
// request that can't start on time counts as failed: fast answers to half the load aren't a pass.
import http from 'k6/http';
import { Counter, Rate, Trend } from 'k6/metrics';

const apps = __ENV.APPS.split(',');
const clientKeys = __ENV.CLIENT_KEYS.split(',');
const apiKeys = __ENV.API_KEYS.split(',');
const rates = {
    payloads: Number(__ENV.PAYLOAD_RATE || 0),
    evaluations: Number(__ENV.EVALUATION_RATE || 0),
    publishes: Number(__ENV.PUBLISH_RATE || 0),
};
const refused = 1212;
const timedOut = 1050;

const metrics = {};
for (const kind of Object.keys(rates)) {
    metrics[kind] = {
        ms: new Trend(`${kind}_ms`, true),
        failed: new Rate(`${kind}_failed`),
        done: new Counter(`${kind}_done`),
    };
}
const reasons = Object.fromEntries(
    ['timed_out', 'refused', 'answered_an_error', 'other'].map((reason) => [reason, new Counter(`failed_${reason}`)]),
);
const failovers = new Counter('failovers');
const notModified = new Counter('not_modified');

export const options = {
    discardResponseBodies: true,
    // The publisher stays signed in from one publish to the next.
    noCookiesReset: true,
    summaryTrendStats: ['min', 'med', 'avg', 'p(95)', 'p(99)', 'max'],
    scenarios: Object.fromEntries(
        Object.entries(rates)
            .filter(([, rate]) => rate > 0)
            .map(([exec, rate]) => [
                exec,
                {
                    executor: 'constant-arrival-rate',
                    exec,
                    rate,
                    timeUnit: '1s',
                    duration: __ENV.DURATION,
                    gracefulStop: '10s',
                    // One publisher, since each publish needs the number after the last one.
                    preAllocatedVUs: exec === 'publishes' ? 1 : Math.min(1000, Math.max(10, rate)),
                    maxVUs: exec === 'publishes' ? 1 : Math.min(2000, Math.max(50, rate * 2)),
                },
            ]),
    ),
};

const pick = (list) => list[Math.floor(Math.random() * list.length)];

export function setup() {
    const etags = {};
    const groups = {};
    for (const key of clientKeys) {
        const response = http.get(`${apps[0]}/api/sdk/${key}`, { responseType: 'text' });
        etags[key] = response.headers.Etag;
        groups[key] = response.json('groups_version');
    }

    return { etags, groups };
}

/** Goes to one app, or to another when that one isn't listening, as a load balancer would. */
function send(kind, request) {
    const app = pick(apps);
    let response = request(app);
    if (response.error_code === refused && apps.length > 1) {
        failovers.add(1);
        response = request(pick(apps.filter((other) => other !== app)));
    }

    return record(kind, response);
}

function reasonFor({ status, error_code: code }) {
    if (code === timedOut) {
        return 'timed_out';
    }
    if (code === refused) {
        return 'refused';
    }

    return status >= 400 ? 'answered_an_error' : 'other';
}

function record(kind, response) {
    const failed = response.status < 200 || response.status >= 400;
    metrics[kind].ms.add(response.timings.duration);
    metrics[kind].failed.add(failed);
    metrics[kind].done.add(1);
    if (failed) {
        reasons[reasonFor(response)].add(1);
    }

    return response;
}

// The ETag this client last saw for each key.
let seen;

export function payloads({ etags, groups }) {
    seen ??= { ...etags };
    const key = pick(clientKeys);
    const headers = { 'Accept-Encoding': 'gzip' };
    let query = '';
    // The others are first loads, which hold no groups yet either.
    if (Math.random() < 0.9 && seen[key]) {
        headers['If-None-Match'] = seen[key];
        // No publish here changes a group.
        query = groups[key] ? `?groups=${groups[key]}` : '';
    }
    const response = send('payloads', (app) =>
        http.get(`${app}/api/sdk/${key}${query}`, { headers, timeout: '10s', tags: { name: 'payload' } }),
    );
    if (response.status === 304) {
        notModified.add(1);
    }
    if (response.headers.Etag) {
        seen[key] = response.headers.Etag;
    }
}

const countries = ['BR', 'PT', 'US', 'JP'];
const plans = ['free', 'pro', 'enterprise'];

export function evaluations() {
    const user = Math.ceil(Math.random() * 20000);
    const body = JSON.stringify({
        attributes: {
            id: `user-${user}`,
            email: `user-${user}@example.com`,
            country: pick(countries),
            plan: pick(plans),
            age: user % 90,
        },
    });
    const headers = { Authorization: `Bearer ${pick(apiKeys)}`, 'Content-Type': 'application/json' };
    send('evaluations', (app) =>
        http.post(`${app}/api/evaluations`, body, { headers, timeout: '10s', tags: { name: 'evaluation' } }),
    );
}

let revision = Number(__ENV.NEXT_REVISION);
let signedIn = false;

/** Submits a form as the browser does, with the token from its cookie. */
function submit(method, path, form) {
    const cookies = http.cookieJar().cookiesForURL(apps[0]);
    const token = decodeURIComponent((cookies['XSRF-TOKEN'] || [''])[0]);

    return http.request(method, `${apps[0]}${path}`, form, {
        headers: { 'X-XSRF-TOKEN': token },
        redirects: 0,
        timeout: '10s',
        tags: { name: `${method} ${path.replace(/\d+/, '{number}')}` },
    });
}

const accepted = ({ status }) => status >= 200 && status < 400;

export function publishes() {
    if (!signedIn) {
        http.get(`${apps[0]}/login`);
        const answer = submit('POST', '/login', { email: __ENV.ADMIN_EMAIL, password: __ENV.ADMIN_PASSWORD });
        signedIn = accepted(answer) && !answer.headers.Location.endsWith('/login');
    }

    const flag = '/flags/load-published';
    const draft = submit('PUT', `${flag}/default-value`, { default_value: `v${revision}-${Date.now()}` });
    if (!accepted(draft)) {
        record('publishes', draft);

        return;
    }
    const response = record('publishes', submit('POST', `${flag}/revisions/${revision}/publications`, {}));
    // There is a draft, so a 404 means that the last publish went through though its answer never
    // came, and that the draft has the next number.
    if (accepted(response) || response.status === 404) {
        revision += 1;
    }
}

export function handleSummary({ metrics: measured }) {
    const values = Object.entries(measured).map(([name, metric]) => [name, metric.values]);

    return { stdout: JSON.stringify(Object.fromEntries(values)) };
}

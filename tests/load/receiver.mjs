// Receives the webhooks, at `/1` to `/5`. A receiver that `POST /hang/{n}` names never answers
// again, and `GET /log` lists what arrived and how long after its event.
import http from 'node:http';

const hanging = new Set();
let log = [];

http.createServer((request, response) => {
    const [, first, second] = request.url.split('/');
    let body = '';
    request.on('data', (chunk) => (body += chunk));
    request.on('end', () => {
        if (first === 'log') {
            response.end(JSON.stringify(log));
        } else if (first === 'hang') {
            hanging.add(second);
            log = [];
            response.end();
        } else if (first === 'recover') {
            hanging.clear();
            response.end();
        } else {
            const { revision, occurred_at: occurredAt } = JSON.parse(body);
            // Both times come from the same machine's clock, which the runner's isn't.
            const seconds = Math.max(0, Date.now() - Date.parse(occurredAt)) / 1000;
            log.push({ receiver: first, revision: revision?.number, seconds });
            if (!hanging.has(first)) {
                response.end();
            }
        }
    });
}).listen(9100);

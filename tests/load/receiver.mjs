// Receives the webhooks, at `/1` to `/5`. A receiver that `POST /hang/{n}` names never answers
// again, and `GET /log` lists what arrived and when.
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
            const { revision, environment } = JSON.parse(body);
            log.push({ receiver: first, at: Date.now(), revision: revision?.number, environment: environment?.key });
            if (!hanging.has(first)) {
                response.end();
            }
        }
    });
}).listen(9100);

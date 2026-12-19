import Echo from 'laravel-echo';

import Pusher from 'pusher-js';
window.Pusher = Pusher;

// The server renders its Reverb settings into the page, so the built bundle has none baked in.
const setting = (name) => document.querySelector(`meta[name="${name}"]`).content;
const endpoint = new URL(setting('reverb-endpoint'));
const tls = endpoint.protocol === 'https:';
const port = Number(endpoint.port) || (tls ? 443 : 80);

window.Echo = new Echo({
    broadcaster: 'reverb',
    key: setting('reverb-key'),
    wsHost: endpoint.hostname,
    wsPort: port,
    wssPort: port,
    forceTLS: tls,
    enabledTransports: ['ws', 'wss'],
});

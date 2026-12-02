# Blindtest on Laravel Rust

A single-room music guessing game ported from [AnnoyingTechnology/laravel-blindtest](https://github.com/AnnoyingTechnology/laravel-blindtest) at commit `c719270`. It keeps the original browser client, Bootstrap theme, Echo event names, and Reverb protocol. Laravel Rust owns the server, sessions, validation, signed URLs, SQLite queries and migrations, console commands, and broadcast publishing.

## Run locally

Requires Rust 1.99+, Node 24, and npm. Run from this directory.

```sh
cp .env.example .env
mkdir -p storage/app/music
cargo run --locked -- key:generate
cargo run --locked -- migrate
cargo run --locked -- music:scan --demo
npm ci
npm run build
```

With your own collection, place ID3v2-tagged MP3s in `storage/app/music/` and run `cargo run --locked -- music:scan`. Scanning replaces the library and starts a fresh round in one transaction. Run it between games. It reports files missing title or artist and leaves the existing catalog intact if zero files qualify.

Start Reverb and the HTTP app in two terminals.

```sh
cargo run --locked -- reverb:start
```

```sh
cargo run --locked
```

Open <http://127.0.0.1:8000> in two browser profiles for two players. Use **Enable audio** if the browser blocks autoplay. Guess the title, artist, or remix. The room accepts ordinary chat and these commands.

| Command | Effect |
| --- | --- |
| `/next [genre] [year]` | Start a new track. Genre matches a substring and a four-digit year selects its decade. No match falls back to the full catalog. |
| `/ff` | Seek forward 30 seconds in each browser. |
| `/clue` | Reveal roughly 20% of the characters and deduct 0.25 from the round’s score multiplier, floored at zero. |
| `/giveup` | Reveal the answers and close scoring for the round. |
| `/reset` | Reset all player scores. |

Exact matches take priority over partial matches. A partial match earns full credit for a word in the correct position, half credit elsewhere, and needs at least 0.33 before the clue multiplier applies. Each track field can be claimed once per round.

## Bring an existing library across

With the PHP app quiesced, take a SQLite backup and place the backup at `storage/app/blindtest.sqlite` before the Rust app’s first `migrate`. Copy the referenced MP3s to `storage/app/music/`. Migration preserves track IDs, the active round and player scores. If several tracks were marked current, it keeps the lowest ID active. Players rejoin using their existing nicknames. Keep the PHP app and its original database available for rollback.

For play across a trusted LAN, set `APP_URL` to the browser-facing HTTP origin, `SERVER_HOST` and `REVERB_SERVER_HOST` to the intended listening addresses, `REVERB_APP_ALLOWED_ORIGINS` to the app hostname, and the `VITE_REVERB_*` settings to the browser-facing Reverb endpoint. Rebuild the browser bundle after changing `VITE_*`. Replace the development Reverb credentials for shared use. Nicknames are claimable and the room’s broadcast channel is public, as in the original. The audio endpoint sends the original MP3 bytes, including any embedded tags. The app is designed for trusted groups.

```sh
cargo test --locked
cargo fmt --check
npm run build
```

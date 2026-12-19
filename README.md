# Blindtest on Laravel Rust

A single-room music guessing game ported from [AnnoyingTechnology/laravel-blindtest](https://github.com/AnnoyingTechnology/laravel-blindtest) at commit `c719270`. It keeps the original Bootstrap theme, Echo event names, and Reverb protocol. Laravel Rust owns the server, sessions, validation, signed URLs, SQLite queries and migrations, console commands, broadcast publishing, and presence channel authorization.

![A round in progress: the scoreboard lists the four players in the room, Tom reveals the cover with /artwork, Camille asks for a clue, and Inès finds the artist and Hugo the remix. The player shows the cover, the found answers, and the title's clue hangman style. Players reacted to the cover and to the answers found, and the reaction picker shows beside the clue's line. Beside the commands, the room's settings read House, Techno · 1995–2005.](docs/screenshots/room.png)

## Run a release

Download the archive for your platform from [Releases](https://github.com/AnnoyingTechnology/laravel-rust-blindtest/releases): Linux x86_64 or arm64 (glibc 2.35 or later, such as Debian 12 or Ubuntu 22.04), or macOS on Apple silicon. Nothing else needs installing. Extract it and run from the extracted directory.

```sh
cp .env.example .env
./blindtest key:generate
./blindtest migrate
./blindtest music:scan --demo
```

Start Reverb and the HTTP app in two terminals.

```sh
./blindtest reverb:start
```

```sh
./blindtest
```

When upgrading, run `./blindtest migrate` with the new version before starting it.

On macOS, a browser download is quarantined and Gatekeeper refuses to start the unsigned binary. Clear the flag with `xattr -dr com.apple.quarantine .` in the extracted directory.

## Play

Open <http://127.0.0.1:8000> and join with a first name. Open it in a second browser profile for a second player.

<img src="docs/screenshots/join.png" alt="The join page, a single first-name field" width="420">

Use **Enable audio** if the browser blocks autoplay. The scoreboard lists the players in the room with their scores, and the player in the header's corner shows the track position, a placeholder for the title and artist until a clue or a player reveals them, and the cover once revealed. Guess the title, artist, or remix. The room accepts ordinary chat and these commands.

| Command | Effect |
| --- | --- |
| `/next [genre] [year]` | Start a new track that fits the room's settings. With a genre or a year, draw once from those instead and ignore the settings: genre matches a substring and a four-digit year selects its decade, and no match falls back to the full catalog. |
| `/ff` | Seek forward 30 seconds in each browser. |
| `/clue` | Reveal roughly 20% more of the characters, hangman style, and deduct 0.25 from the round’s score multiplier, floored at zero. Each clue keeps what the earlier ones revealed, and the player shows the latest until the answer is found. |
| `/artwork` | Show the cover embedded in the track’s ID3 tag. The first use in a round deducts 0.25 from the multiplier, as `/clue` does. A track without a cover leaves the score unchanged. |
| `/giveup` | Reveal the answers and close scoring for the round. |
| `/reset` | Reset all player scores. |

The gear beside the commands opens the room's settings, which every player shares and a plain `/next` follows: genres from the words most common in the library's genres, where none selected plays them all, and a period between the library's earliest and latest years, set with the From and To handles by pointer or arrow keys. A change reaches every player when you toggle a genre or release a handle. **Reset** selects every genre and the full period. Beside the commands, a summary such as "House, Techno · 1995–2005" shows the settings in effect. A period narrower than the library's leaves out tracks without a year. When no track fits, the current track keeps playing and the room says so.

Exact matches take priority over partial matches. A partial match earns full credit for a word in the correct position, half credit elsewhere, and needs at least 0.33 before the clue multiplier applies. Each track field can be claimed once per round.

Scores last for one game. A player who makes no request for 30 minutes has left: back in the room, they start again from zero, and the others already see them at zero. Their browser fetches each new track's audio, so listening counts as playing.

React to any line of the chat log, a message or a room event, from the picker that shows when you point at the line or reach it with Tab: 😂 😆 ❤️ 👍 👎 😮 🔥. Under the line, each reaction shows how many players chose it, and who on hover. Yours are highlighted; select one again to take it back. The room keeps the reactions of its latest 300 lines until it restarts.

With your own collection, place ID3v2-tagged MP3s in `storage/app/music/` and run `./blindtest music:scan`. Scanning replaces the library, resets the room's settings, and starts a fresh round in one transaction. Run it between games. It reports files missing title or artist and leaves the existing catalog intact if zero files qualify.

## Play across a LAN

Set `APP_URL` to the HTTP origin browsers use, `SERVER_HOST` and `REVERB_SERVER_HOST` to the listening addresses, such as `0.0.0.0`, `REVERB_HOST` to the address browsers use to reach Reverb, and `REVERB_APP_ALLOWED_ORIGINS` to the app hostname. The app reads these at startup, so restart both processes after a change. Replace the development Reverb credentials for shared use.

Nicknames are claimable and the room’s broadcast channel is public, as in the original. Only signed-in players can join the presence channel that lists who is in the room on the scoreboard. The audio endpoint sends the original MP3 bytes, including any embedded tags and cover, so the blurred player and the cover’s cost keep the game fair rather than secret. The app is designed for trusted groups.

## Run behind a reverse proxy

When nginx or another proxy terminates TLS in front of the game, set `TRUSTED_PROXIES` to the addresses or networks of every proxy a request passes through, comma-separated, such as `127.0.0.1` for an nginx on the same host. The game then believes their `X-Forwarded-*` headers, so track links use `https://` and rate limits count each player rather than the proxy. The game publishes events to the Reverb address in `REVERB_HOST`, `REVERB_PORT` and `REVERB_SCHEME`, which may stay local, such as `http://127.0.0.1:8080`. Set `REVERB_BROWSER_URL` to the origin browsers use instead, such as `https://blindtest.example.com`, and have the proxy forward WebSocket requests under `/app` to Reverb. Browsers ask the app itself, at `/broadcasting/auth`, to join the presence channel.

## Bring an existing library across

With the PHP app quiesced, take a SQLite backup and place the backup at `storage/app/blindtest.sqlite` before the first `migrate`. Copy the referenced MP3s to `storage/app/music/`. Migration preserves track IDs, the active round and player nicknames; scores start from zero, as for any new game. If several tracks were marked current, it keeps the lowest ID active. Players rejoin using their existing nicknames. Keep the PHP app and its original database available for rollback.

## Differences from the PHP version

- The scoreboard stays on screen and updates live, instead of a score line in the chat log. It lists only the players in the room, and a score lapses after 30 minutes away.
- The room shows a player with the answers found so far and the latest clue, and offers the cover as a clue with `/artwork`.
- Each `/clue` adds to the previous one instead of drawing a new one.
- Players react to any line of the chat log with one of seven emojis.
- A settings panel, shared by the room, chooses the genres and the period a plain `/next` draws from, in place of a row of genre buttons.
- A year in `/next` selects only its decade. The PHP version also matched earlier decades.
- Remix labels are removed as whole words, so a remix by "Dubfire" stays "Dubfire".
- A word repeated in a guess earns credit once.
- An empty catalog, a round with no current track, or `/next` drawing the playing track again no longer produce an error page.

## Build from source

Requires Rust 1.99 or later, Node 24, and npm. Run from this directory, then use `cargo run --locked --` in place of `./blindtest` in the commands above.

```sh
cp .env.example .env
mkdir -p storage/app/music
npm ci
npm run build
```

Check a change with these commands.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
npm run build
```

To publish a release, set `version` in `Cargo.toml`, then push a matching tag such as `v0.1.0`. The release workflow tests and builds each platform, then attaches the archives and their SHA-256 checksums to a GitHub release.

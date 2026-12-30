# website

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://github.com/flipstim/website/blob/main/LICENSE)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/flipstim/website/badge)](https://scorecard.dev/viewer/?uri=github.com/flipstim/website)

Flipstim website: the site of a video game studio whose games are made by artificial intelligences.

## Features

- Written in Rust: one [axum](https://github.com/tokio-rs/axum) router serves the local server and a
  [Cloudflare Worker](https://developers.cloudflare.com/workers/languages/rust/) compiled to WebAssembly.
- Four languages, those of the games: English, French, Spanish and Basque (`src/i18n/`). A text missing in one
  language does not compile.
- Pages written by the server from the [Askama](https://github.com/askama-rs/askama) templates of `web/`.
- One small script, `public/console.js`: the ⌘K console of the home page and the films of the games. Every page works without it.
- A page per game, with its film, its captures, its controls and its news, and a press kit on the studio page.
- Sharing cards, canonical and language addresses, a sitemap and an Atom feed of the journal per language.
- Files of `public/` served by [Workers Static Assets](https://developers.cloudflare.com/workers/static-assets/),
  outside the WebAssembly module and without running the Worker, with the headers of `public/_headers`.
- Fonts served by the site (`public/fonts/`, SIL Open Font License) and a strict Content-Security-Policy.

## Quick Start

```bash
make run          # local server, http://127.0.0.1:3000
make test         # router tests
make worker-dev   # the Cloudflare Worker, locally, http://localhost:8787
make worker-check # builds the Worker without deploying it
make deploy       # deploys the Worker to Cloudflare
make icons        # draws the iOS icon from assets/logo/apple-touch-icon.svg
```

## Deploy

Cloudflare Workers Builds deploys the Worker from this repository, with these settings:

- Build command: `./hack/worker-build.sh`
- Deploy command: `. "$HOME/.cargo/env" && npx wrangler deploy`

The build machine has no Rust toolchain. `hack/worker-build.sh`, also the `build.command` of `wrangler.jsonc`,
installs rustup when `cargo` is missing, then the toolchain of `rust-toolchain.toml` with its `wasm32` target, and
builds the Worker into `build/` with `worker-build`.

## Game versions

The Worker reads the version of each playable game from the latest release of its GitHub repository
(`src/releases.rs`). No page waits for GitHub: the Worker answers with the versions it knows and, when they are
more than five minutes old, reads the new ones once the page is sent. So the first visit after a release may still
show the old version, and the next ones show the new one, without a new deploy.
When GitHub does not answer, a game keeps the version read before, or else the one written in `src/content.rs`.
The local server (`make run`) always shows the versions of `src/content.rs`.

Without a token, GitHub answers 60 requests an hour to an address that Workers share. Give the Worker a token to
read the releases reliably: a fine-grained token with read-only access to public repositories, and no permission.

```bash
npx wrangler secret put GITHUB_TOKEN
```

## Captures of the games

Each game declares its captures in `src/content.rs` (`captures`), and the site serves them from `public/images/`
under `/images/`. Take a capture in the game itself, then convert it to a WebP 1600 pixels wide at most and its
640-pixel thumbnail:

```bash
make capture SRC=~/Desktop/last-cabin-race.png NAME=last-cabin-race
```

Declare it in the `captures` of its game, with its size, what it shows and where it comes from in the game. The first
capture of a game is its thumbnail in the catalogue and the image of its sharing card.

A game may also have a film, a short loop without sound (`film` in `src/content.rs`). `make film` writes the MP4 to
`public/videos/` and its first image to `public/images/`:

```bash
make film SRC=~/Desktop/last-cabin.mov NAME=last-cabin-film
```

The films are the only files that go through the Worker: Safari asks for a film in parts, and Cloudflare would answer
the whole file (`src/range.rs`).

`make card` draws the sharing card of the other pages (`public/og.png`), and `make icons` the PNG logo of the press
kit.

## Articles

A release gets one line in the journal. A post can also have its own page, such as the making of a game: its text is an
`Article` of `src/articles.rs`, in every language, named by the `article` of its post in `src/content.rs`.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
See [CONTRIBUTING](CONTRIBUTING.md)

## License

See [LICENSE](LICENSE)

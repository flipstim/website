# website

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://github.com/flipstim/website/blob/main/LICENSE)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/flipstim/website/badge)](https://scorecard.dev/viewer/?uri=github.com/flipstim/website)

Flipstim website: the site of a video game studio whose games are made by artificial intelligences.

## Features

- Written in Rust: one [axum](https://github.com/tokio-rs/axum) router serves the local server and a
  [Cloudflare Worker](https://developers.cloudflare.com/workers/languages/rust/) compiled to WebAssembly.
- Pages written by the server from the [Askama](https://github.com/askama-rs/askama) templates of `web/`.
- One small script, `web/console.js`: the ⌘K console of the home page. Every page works without it.
- Fonts served by the site (`assets/fonts/`, SIL Open Font License) and a strict Content-Security-Policy.

## Quick Start

```bash
make run          # local server, http://127.0.0.1:3000
make test         # router tests
make worker-dev   # the Cloudflare Worker, locally, http://localhost:8787
make worker-check # builds the Worker without deploying it
make deploy       # deploys the Worker to Cloudflare
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
See [CONTRIBUTING](CONTRIBUTING.md)

## License

See [LICENSE](LICENSE)

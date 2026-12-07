# hello

A small, production-ready Rust web server built with [axum](https://github.com/tokio-rs/axum) and
[Datastar](https://data-star.dev/) server-sent events. Delivers a static, x86-64, statically-linked
binary that serves HTML and JSON endpoints.

## Endpoints

| Endpoint | Response | Notes |
|----------|----------|-------|
| `GET /` | `text/html` | "Hello rusty world!" page |
| `GET /time` | `application/json` | `{"time": "<RFC3339, 0.1 ms>"}` |
| `GET /time?html` | `text/html` | Page whose time updates via Datastar SSE every 300 ms |
| `GET /time/stream` | `text/event-stream` | Internal Datastar SSE stream (used by `/time?html`) |

## Tech stack

- [axum 0.8](https://github.com/tokio-rs/axum) — web framework
- [tokio](https://tokio.rs) — async runtime
- [datastar 0.4](https://github.com/starfederation/datastar-rust) (axum feature) — Datastar SSE SDK
- [chrono](https://github.com/chronotope/chrono) — time formatting
- [serde](https://serde.rs) — JSON serialization
- [tower-http](https://github.com/tower-rs/tower-http/tree/master/trace) — request tracing
- [tracing](https://github.com/tokio-rs/tracing) / [tracing-subscriber](https://github.com/tokio-rs/tracing/tree/master/tracing-subscriber) — structured logging

Styling uses [open-props](https://open-props.style/) loaded from CDN, with Datastar (`datastar.js` v1.0.5) handling the live time updates.

## Build

Static x86-64 release build (via `cargo` inside the project's Rust toolchain container):

```sh
RUSTFLAGS="-C target-feature=+crt-static" \
  cargo build --release --target x86_64-unknown-linux-gnu
```

Binary: `target/x86_64-unknown-linux-gnu/release/hello`

## Run

The server binds to `0.0.0.0` on the port given by the `PORT` environment variable, defaulting to `8080`:

```sh
PORT=8080 ./target/x86_64-unknown-linux-gnu/release/hello
```

Then open `http://localhost:8080/` (or `http://localhost:8080/time?html` for the live-updating time page).

## License

Licensed under the [Apache License, Version 2.0](LICENSE).

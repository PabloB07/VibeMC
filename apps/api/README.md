# VibeMC API

[English](./README.md) | [Español](./README.es.md)

The cloud API is a separate Rust service built with Axum, Tokio, and SQLx. This
choice follows the repository's framework research: Laravel Rust is real, but
its first beta is too new to be the production foundation for authentication
and user data.

## Local setup

The API requires Rust 1.94 or newer (SQLx 0.9 MSRV).

1. Create a PostgreSQL database and user.
2. Copy `.env.example` to `.env` and replace the placeholder `DATABASE_URL`.
3. Export the variables from that file in your shell; the service deliberately
   does not load dotenv files implicitly.
4. Run `cargo run --manifest-path apps/api/Cargo.toml`.

The API runs migrations at startup. Keep real credentials out of source control
and use a secret manager in deployed environments.

## Endpoints

- `GET /api/v1/health`: process liveness; does not query PostgreSQL.
- `GET /api/v1/ready`: checks the PostgreSQL connection and returns `503` when
  the database is unavailable. It does not expose connection details.
- `POST /api/v1/auth/github/device`: starts a GitHub Device Flow.
- `POST /api/v1/auth/github/poll`: polls the device authorization and returns a
  VibeMC session after the user approves it; `202` means the user has not
  completed approval yet.
- `GET /api/v1/auth/me` and `POST /api/v1/auth/logout`: retrieve the current
  account and revoke its VibeMC session; both require a bearer session token.
- `POST /api/v1/assistant/generate`: generates a bounded code proposal and
  requires a bearer session token.

The migrations create internal users, provider identities, hashed sessions,
RBAC tables, and per-user assistant request accounting. GitHub Device Flow
provides OAuth for the desktop app without embedding a client secret. Configure
a GitHub OAuth App with Device Flow enabled and set
`GITHUB_OAUTH_CLIENT_ID`; the API only stores verified GitHub email addresses
and never persists the GitHub access token.

The authenticated `POST /api/v1/assistant/generate` route forwards a bounded
project context to NVIDIA's OpenAI-compatible NIM chat-completions API. Set
`NVIDIA_API_KEY` on the API server (never in the desktop app) and optionally
choose `NVIDIA_MODEL`. The default model is
`moonshotai/kimi-k3.1-pro`. Requests require a VibeMC session and
are limited to 10 per user per minute. Generated edits are restricted to Java
source and resources; build files and dependency changes are rejected.

For the local WSL service, put the key in `apps/api/.env` and restart the
service with `sudo systemctl restart vibemc-api`. Do not put the key in the
desktop app, `.env.example`, or chat messages.

The desktop app defaults to `http://127.0.0.1:8080`; set `VIBEMC_API_URL` or
change the API URL in the app to use a deployed HTTPS API. For remote access,
configure `API_BIND` for the deployment's network interface and place the
service behind TLS. GitHub login and the assistant remain unavailable until
the API, PostgreSQL, GitHub OAuth client ID, and NVIDIA key are configured.

## Tests

```sh
cargo test --manifest-path apps/api/Cargo.toml
cargo fmt --manifest-path apps/api/Cargo.toml -- --check
```

HTTP behavior and settings validation run without a database. A live readiness
and migration check requires a PostgreSQL instance configured through
`DATABASE_URL`.

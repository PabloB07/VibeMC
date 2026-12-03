# VibeMC API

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

The initial migration creates internal users, provider identities, hashed
sessions, and RBAC tables. It does not create a default administrator or expose
authentication, project-sync, or administration routes yet. Those features
must be implemented and tested before the API is used for real accounts.

## Tests

```sh
cargo test --manifest-path apps/api/Cargo.toml
cargo fmt --manifest-path apps/api/Cargo.toml -- --check
```

HTTP behavior and settings validation run without a database. A live readiness
and migration check requires a PostgreSQL instance configured through
`DATABASE_URL`.

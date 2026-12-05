# Backend Framework Reality Check — VibeMC

[English](./backend-framework-reality.md) | [Español](./backend-framework-reality.es.md)

**Researched 2026-12-02. All versions verified directly against the crates.io and GitHub APIs.**

## VERDICT

**"Laravel Rust" is REAL — but NOT mature.** As of today it is a **1-day-old, pre-1.0 beta** (announced Dec 1, 2026 by Taylor Otwell; crate `laravel-rust` v0.1.4 published 2026-12-01). It exists officially (`laravel/rust-framework` on GitHub, MIT, docs at laravel.com/rust) and is genuinely full-featured, but it has **no 1.0 release, no semver stability guarantee, ~200 open issues, and three days of production history**. The project brief's premise ("Laravel Rust for cloud backend services") is therefore risky, not fictional.

**Recommendation:** For VibeMC's cloud backend today, build on the **mature stack Laravel Rust itself sits on: Axum + Tokio + sqlx**. Revisit Laravel Rust for future greenfield work once it hits 1.0 (expected "in the coming weeks/months" per the announcement).

## Evidence: Laravel Rust exists

- **crates.io** — `laravel-rust`: v0.1.4, published 2026-12-01, 24,140 downloads, repo `github.com/laravel/rust-framework`, homepage `laravel.com/rust`, keywords `http, web, framework, axum, laravel`, not yanked. (The unrelated `laravel` crate on crates.io is a 2022 deployment helper — different project.)
- **GitHub** — `laravel/rust-framework`: created 2026-10-05, **684 stars, 141 forks, 207 open issues**, MIT.
- **Official blog** (laravel.com/blog/introducing-laravel-for-rust, Dec 1 2026): "first beta", explicitly **built on Axum and Tokio**; routing, typed validation, models, migrations (PostgreSQL/MySQL/MariaDB/SQLite), queues, durable workflows, mail, broadcasting, Inertia, built-in auth/authorization, OTel tracing, social login (Google/GitHub/Microsoft — **Discord not included**), agent skills.
- **Maturity gap:** pre-1.0 API churn; 200+ open issues after launch day; the blog itself says feature gaps remain "within the coming weeks."

## Recommended replacement stack (versions verified 2026-12-02)

| Concern | Crate | Version | Notes |
|---|---|---|---|
| Web framework | `axum` | **0.8.9** | tokio-rs; the de-facto standard; no official ORM or auth |
| Runtime | `tokio` | **1.54.1** | |
| HTTP middleware / rate limiting | `tower-http` | **0.7.1** | includes `RateLimitLayer`; per-user/IP limiting typically needs `governor` |
| Extractors / CSP | `axum-extra` | **0.12.6** | |
| ORM / query builder | `sqlx` | **0.9.1** | de-facto companion to Axum (Laravel Rust itself uses it); compile-time-checked macros |
| ORM (alternative) | `sea-orm` | **2.0.4** | async, ActiveRecord-style; good if you prefer entities over raw SQL macros |
| Password hashing | `argon2` | **0.6.0** | RustCrypto `password-hashes` crate |
| JWTs | `jsonwebtoken` | **12.0.0** | |
| Auth/sessions (Axum) | `axum-login` / `tower-sessions` | **0.19.0** / **0.15.0** | session-based auth for a Discord-login web app |
| OAuth2 client | `oauth2` | **5.0.0** | authorization code + PKCE (S256) |
| Redis | `redis` / `deadpool-redis` | **1.8.3** / **0.23.1** | connection pooling via deadpool |
| OpenAPI | `utoipa` (or `aide`) | **6.0.0** (or **0.15.1**) | Axum support in both |
| Alternative framework | `actix-web` | **4.20.0** | mature since 2017; sessions via `actix-identity` 0.10.0; no official ORM either |
| HTTP client (OAuth/exchange) | `reqwest` | **0.13.5** | |

Neither Axum nor Actix-web ships an official ORM or built-in auth — that is inherent to the ecosystem, not a defect. Axum is the recommended default; choose Actix-web only for actor-model workloads.

## Discord OAuth2 (verified from discord.com/developers/docs/topics/oauth2)

- **Endpoints:** authorize `https://discord.com/oauth2/authorize` → token `https://discord.com/api/oauth2/token` → revoke `https://discord.com/api/oauth2/token/revoke`. Token endpoints accept **only `application/x-www-form-urlencoded`** (JSON is rejected).
- **Authorization code flow:** redirect with `response_type=code`, `client_id`, `redirect_uri`, space-separated `scope`, and `state`. Callback returns `code`, `state`, and `iss=https://discord.com`. Exchange with `grant_type=authorization_code` + `code` + `redirect_uri` via HTTP Basic or `client_secret_post`. Response: `access_token` (Bearer), `expires_in` (604,800s ≈ 7 days), `refresh_token`, `scope`. Refresh via `grant_type=refresh_token`.
- **Scopes:** `identify` (basic `/users/@me`), `email` (adds verified-ish email to `/users/@me`), `guilds` (user's guild list). Others: `connections`, `guilds.join`.
- **PKCE:** supported — `token_endpoint_auth_methods_supported` lists `none` (public clients) usable with an **S256 `code_verifier`** on code exchange. Docs discourage the implicit grant; use code + PKCE.
- **Security requirements:** use `state` (CSRF, not enforced by Discord but "highly recommended"); validate the `iss` parameter against Discord's authorization-server metadata to prevent mix-up attacks. Confirmation email must be verified; roles/guild membership should be treated as authorization data, refreshed after each login.

## Why Discord user IDs are risky as sole identity (analysis, not a doc claim)

Discord IDs are immutable *per account*, but accounts can be **deleted, sold (against ToS but common), or compromised**; users can also **deauthorize your app in Discord settings**, invalidating the linkage. Mapping a Discord ID directly to a local account with no internal user record means: lost/transferred accounts lose all data, and account takeovers are indistinguishable from legitimate logins. **Recommendations:** (1) an internal `users` table is the source of truth; (2) a separate `user_identities(provider, provider_user_id)` table allowing multiple links per user (Discord + email/password + future providers); (3) only auto-link when the OAuth `email` is verified, and require an authenticated session to *add* a new identity link; (4) derive RBAC (roles per guild) from the `guilds` scope data at each login, never as identity; (5) store refresh tokens encrypted (argon2 hashes are for passwords, not tokens — use app-level encryption for tokens).
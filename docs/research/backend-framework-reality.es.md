# Evaluación de la realidad de los frameworks backend — VibeMC

[English](./backend-framework-reality.md) | [Español](./backend-framework-reality.es.md)

**Investigación del 2026-12-02. Todas las versiones se verificaron directamente con las API de crates.io y GitHub.**

## VEREDICTO

**«Laravel Rust» EXISTE, pero NO es maduro.** A la fecha de esta investigación
era una beta anterior a 1.0 de un solo día (anunciada el 1 de diciembre de 2026
por Taylor Otwell; crate `laravel-rust` v0.1.4 publicado el 2026-12-01).
Existe oficialmente (`laravel/rust-framework` en GitHub, licencia MIT y
documentación en laravel.com/rust) y tiene muchas funciones, pero **no tiene
versión 1.0, garantía de estabilidad semver, alrededor de 200 issues abiertos
ni historial de producción más allá de unos días**. Por tanto, la premisa del
brief («Laravel Rust para servicios backend en la nube») es arriesgada, no
ficticia.

**Recomendación:** para el backend en la nube de VibeMC, usar la pila madura en
la que se basa el propio Laravel Rust: **Axum + Tokio + sqlx**. Reconsiderar
Laravel Rust para proyectos nuevos cuando alcance 1.0 (la previsión del anuncio
era «en las próximas semanas/meses»).

## Evidencia de que Laravel Rust existe

- **crates.io** — `laravel-rust`: v0.1.4, publicado el 2026-12-01, 24.140
  descargas, repositorio `github.com/laravel/rust-framework`, sitio
  `laravel.com/rust`, palabras clave `http, web, framework, axum, laravel`,
  no retirado. El crate no relacionado `laravel` de crates.io es un helper de
  despliegue de 2022: se trata de otro proyecto.
- **GitHub** — `laravel/rust-framework`: creado el 2026-10-05, **684 estrellas,
  141 forks y 207 issues abiertos**, licencia MIT.
- **Blog oficial** (laravel.com/blog/introducing-laravel-for-rust, 1 dic. 2026):
  «primera beta», **construido sobre Axum y Tokio**; incluye routing, validación
  tipada, modelos, migraciones (PostgreSQL/MySQL/MariaDB/SQLite), colas,
  workflows duraderos, correo, broadcasting, Inertia, autenticación/
  autorización integradas, trazas OTel, login social (Google/GitHub/Microsoft;
  **no incluye Discord**) y skills para agentes.
- **Brecha de madurez:** API anterior a 1.0 sujeta a cambios; más de 200 issues
  abiertos tras el día de lanzamiento; el propio blog reconoce que faltan
  funcionalidades y que llegarán «en las próximas semanas».

## Pila alternativa recomendada (versiones verificadas el 2026-12-02)

| Necesidad | Crate | Versión | Notas |
|---|---|---:|---|
| Framework web | `axum` | **0.8.9** | tokio-rs; estándar de facto; sin ORM ni autenticación oficiales |
| Runtime | `tokio` | **1.54.1** | |
| Middleware HTTP / límites de tasa | `tower-http` | **0.7.1** | incluye `RateLimitLayer`; límites por usuario/IP suelen requerir `governor` |
| Extractores / CSP | `axum-extra` | **0.12.6** | |
| ORM / constructor de consultas | `sqlx` | **0.9.1** | compañero de facto de Axum (lo usa Laravel Rust); macros verificadas en compilación |
| ORM (alternativa) | `sea-orm` | **2.0.4** | asíncrono, estilo ActiveRecord; útil si se prefieren entidades frente a macros SQL |
| Hash de contraseñas | `argon2` | **0.6.0** | crate `password-hashes` de RustCrypto |
| JWT | `jsonwebtoken` | **12.0.0** | |
| Sesiones/autenticación (Axum) | `axum-login` / `tower-sessions` | **0.19.0** / **0.15.0** | autenticación basada en sesión para una app web con login de Discord |
| Cliente OAuth2 | `oauth2` | **5.0.0** | authorization code + PKCE (S256) |
| Redis | `redis` / `deadpool-redis` | **1.8.3** / **0.23.1** | pool de conexiones mediante deadpool |
| OpenAPI | `utoipa` (o `aide`) | **6.0.0** (o **0.15.1**) | ambos ofrecen soporte para Axum |
| Framework alternativo | `actix-web` | **4.20.0** | maduro desde 2017; sesiones con `actix-identity` 0.10.0; tampoco tiene ORM oficial |
| Cliente HTTP (OAuth/intercambio) | `reqwest` | **0.13.5** | |

Ni Axum ni Actix-web incluyen ORM oficial o autenticación integrada; eso es
propio del ecosistema, no un defecto. Axum es la opción predeterminada
recomendada; elegir Actix-web solo para cargas de trabajo que necesiten su
modelo de actores.

## Discord OAuth2 (verificado en discord.com/developers/docs/topics/oauth2)

- **Endpoints:** autorización `https://discord.com/oauth2/authorize` → token
  `https://discord.com/api/oauth2/token` → revocación
  `https://discord.com/api/oauth2/token/revoke`. Los endpoints de token aceptan
  **solo `application/x-www-form-urlencoded`**; rechazan JSON.
- **Flujo authorization code:** redirigir con `response_type=code`, `client_id`,
  `redirect_uri`, `scope` separado por espacios y `state`. El callback devuelve
  `code`, `state` e `iss=https://discord.com`. Intercambiar con
  `grant_type=authorization_code` + `code` + `redirect_uri`, mediante HTTP
  Basic o `client_secret_post`. La respuesta contiene `access_token` (Bearer),
  `expires_in` (604.800 s, aproximadamente 7 días), `refresh_token` y `scope`.
  La renovación usa `grant_type=refresh_token`.
- **Scopes:** `identify` (datos básicos de `/users/@me`), `email` (añade a
  `/users/@me` un correo cuya verificación es aproximada), `guilds` (lista de
  servidores del usuario). Otros: `connections`, `guilds.join`.
- **PKCE:** compatible; `token_endpoint_auth_methods_supported` enumera `none`
  para clientes públicos, utilizable con un `code_verifier` **S256** al
  intercambiar el código. La documentación desaconseja implicit grant; usar
  code + PKCE.
- **Requisitos de seguridad:** usar `state` contra CSRF (Discord no lo exige,
  pero lo «recomienda encarecidamente»); validar `iss` contra los metadatos del
  servidor de autorización de Discord para evitar ataques de confusión de
  proveedor. El correo de confirmación debe estar verificado; los roles y la
  pertenencia a servidores son datos de autorización y deben actualizarse tras
  cada inicio de sesión.

## Riesgos de usar el ID de Discord como única identidad

Este análisis no es una afirmación de la documentación de Discord. Los ID de
Discord son inmutables *por cuenta*, pero una cuenta se puede **eliminar,
vender (contra los Términos de Servicio, aunque ocurre), o comprometer**; el
usuario también puede **revocar la autorización de la app desde los ajustes de
Discord**, invalidando la vinculación. Si se asigna un ID de Discord directamente
a una cuenta local sin un registro de usuarios interno, perder o transferir la
cuenta implica perder los datos, y no es posible distinguir una toma de cuenta
de un inicio de sesión legítimo.

**Recomendaciones:** (1) una tabla interna `users` debe ser la fuente de verdad;
(2) una tabla `user_identities(provider, provider_user_id)` separada debe
permitir varias identidades por usuario (Discord, email/contraseña y futuros
proveedores); (3) vincular automáticamente solo si el email OAuth está
verificado y exigir una sesión autenticada para *añadir* una identidad; (4)
derivar RBAC (roles por servidor) de los datos del scope `guilds` en cada login,
nunca tratarlos como identidad; (5) cifrar los refresh tokens (Argon2 sirve
para hashes de contraseñas, no de tokens; usar cifrado de aplicación para estos).

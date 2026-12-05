use crate::state::AppState;
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

const GITHUB_DEVICE_URL: &str = "https://github.com/login/device/code";
const GITHUB_ACCESS_TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
const GITHUB_USER_URL: &str = "https://api.github.com/user";
const GITHUB_EMAILS_URL: &str = "https://api.github.com/user/emails";
const SESSION_LIFETIME_DAYS: i64 = 30;

#[derive(Debug)]
pub(crate) struct ApiError {
    pub(crate) status: StatusCode,
    pub(crate) message: &'static str,
}

impl ApiError {
    fn new(status: StatusCode, message: &'static str) -> Self {
        Self { status, message }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(serde_json::json!({ "error": self.message })),
        )
            .into_response()
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct DeviceFlowStart {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    interval: u64,
}

#[derive(Deserialize)]
pub(crate) struct DeviceFlowPollRequest {
    device_code: String,
    interval: Option<u64>,
}

#[derive(Serialize)]
pub(crate) struct DeviceFlowPollResponse {
    status: &'static str,
    interval: Option<u64>,
    expires_in: Option<i64>,
    session_token: Option<String>,
    user: Option<UserProfile>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct UserProfile {
    id: String,
    login: String,
    display_name: String,
    email: Option<String>,
}

#[derive(Deserialize)]
struct GithubTokenResponse {
    access_token: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct GithubUser {
    id: u64,
    login: String,
    name: Option<String>,
}

#[derive(Deserialize)]
struct GithubEmail {
    email: String,
    primary: bool,
    verified: bool,
}

#[derive(Serialize)]
pub(crate) struct AuthResponse {
    user: UserProfile,
}

pub(crate) async fn start_github_device_flow(
    State(state): State<AppState>,
) -> Result<Json<DeviceFlowStart>, ApiError> {
    let client_id = state.github_client_id.as_deref().ok_or_else(|| {
        ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "GitHub OAuth no está configurado.",
        )
    })?;

    let response = state
        .http
        .post(GITHUB_DEVICE_URL)
        .header(header::ACCEPT, "application/json")
        .form(&[("client_id", client_id), ("scope", "read:user user:email")])
        .send()
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "No se pudo contactar con GitHub OAuth.",
            )
        })?;

    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), "GitHub device authorization request failed");
        return Err(ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub rechazó iniciar el inicio de sesión.",
        ));
    }

    let flow = response.json::<DeviceFlowStart>().await.map_err(|_| {
        ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub devolvió una respuesta de autorización inválida.",
        )
    })?;
    if flow.device_code.is_empty()
        || flow.device_code.len() > 1024
        || flow.user_code.is_empty()
        || flow.user_code.len() > 64
        || !valid_github_verification_uri(&flow.verification_uri)
        || flow.expires_in == 0
        || flow.interval == 0
    {
        return Err(ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub devolvió datos de autorización inválidos.",
        ));
    }
    Ok(Json(flow))
}

pub(crate) async fn poll_github_device_flow(
    State(state): State<AppState>,
    Json(request): Json<DeviceFlowPollRequest>,
) -> Result<Response, ApiError> {
    let client_id = state.github_client_id.as_deref().ok_or_else(|| {
        ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "GitHub OAuth no está configurado.",
        )
    })?;
    if request.device_code.is_empty() || request.device_code.len() > 1024 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "El código del flujo de GitHub no es válido.",
        ));
    }

    let response = state
        .http
        .post(GITHUB_ACCESS_TOKEN_URL)
        .header(header::ACCEPT, "application/json")
        .form(&[
            ("client_id", client_id),
            ("device_code", request.device_code.as_str()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ])
        .send()
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "No se pudo consultar la autorización de GitHub.",
            )
        })?;

    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), "GitHub device token request failed");
        return Err(ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub no pudo completar la autorización.",
        ));
    }
    let token_response = response.json::<GithubTokenResponse>().await.map_err(|_| {
        ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub devolvió una respuesta de autorización inválida.",
        )
    })?;

    let Some(access_token) = token_response.access_token else {
        return match token_response.error.as_deref() {
            Some("authorization_pending") => Ok((
                StatusCode::ACCEPTED,
                Json(DeviceFlowPollResponse {
                    status: "pending",
                    interval: Some(request.interval.unwrap_or(5).clamp(1, 60)),
                    expires_in: None,
                    session_token: None,
                    user: None,
                }),
            )
                .into_response()),
            Some("slow_down") => Ok((
                StatusCode::ACCEPTED,
                Json(DeviceFlowPollResponse {
                    status: "pending",
                    interval: Some(request.interval.unwrap_or(5).saturating_add(5).clamp(1, 60)),
                    expires_in: None,
                    session_token: None,
                    user: None,
                }),
            )
                .into_response()),
            Some("expired_token") => Err(ApiError::new(
                StatusCode::GONE,
                "El código de inicio de sesión expiró. Inténtalo otra vez.",
            )),
            Some("access_denied") => Err(ApiError::new(
                StatusCode::FORBIDDEN,
                "Se rechazó el inicio de sesión con GitHub.",
            )),
            _ => Err(ApiError::new(
                StatusCode::BAD_GATEWAY,
                "GitHub devolvió un error de autorización.",
            )),
        };
    };

    if access_token.len() > 4096 {
        return Err(ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub devolvió un token inválido.",
        ));
    }
    let user = fetch_github_profile(&state, &access_token).await?;
    let user = persist_github_identity(&state.pool, user).await?;
    let session_token = Uuid::new_v4().simple().to_string();
    let token_hash = hash_session_token(&session_token);
    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash, expires_at) \
         VALUES ($1, $2, $3, now() + ($4 * interval '1 day'))",
    )
    .bind(Uuid::new_v4())
    .bind(Uuid::parse_str(&user.id).map_err(|_| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo crear la sesión.",
        )
    })?)
    .bind(token_hash.as_slice())
    .bind(SESSION_LIFETIME_DAYS)
    .execute(&state.pool)
    .await
    .map_err(|error| {
        tracing::error!(%error, "Could not create authenticated session");
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo crear la sesión.",
        )
    })?;

    Ok(Json(DeviceFlowPollResponse {
        status: "authorized",
        interval: None,
        expires_in: Some(SESSION_LIFETIME_DAYS * 24 * 60 * 60),
        session_token: Some(session_token),
        user: Some(user),
    })
    .into_response())
}

async fn fetch_github_profile(
    state: &AppState,
    access_token: &str,
) -> Result<UserProfile, ApiError> {
    let user_response = state
        .http
        .get(GITHUB_USER_URL)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "No se pudo verificar la cuenta de GitHub.",
            )
        })?;
    if !user_response.status().is_success() {
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "GitHub no autorizó el acceso a la cuenta.",
        ));
    }
    let account = user_response.json::<GithubUser>().await.map_err(|_| {
        ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub devolvió un perfil inválido.",
        )
    })?;

    let email_response = state
        .http
        .get(GITHUB_EMAILS_URL)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "No se pudieron consultar los correos de GitHub.",
            )
        })?;
    if !email_response.status().is_success() {
        return Err(ApiError::new(
            StatusCode::BAD_GATEWAY,
            "GitHub no permitió consultar los correos de la cuenta.",
        ));
    }
    let emails = email_response
        .json::<Vec<GithubEmail>>()
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "GitHub devolvió una lista de correos inválida.",
            )
        })?;
    let verified_email = emails
        .into_iter()
        .find(|email| email.primary && email.verified)
        .map(|email| email.email);

    let login = account.login;
    let display_name = account
        .name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| login.clone());
    Ok(UserProfile {
        id: account.id.to_string(),
        login,
        display_name,
        email: verified_email,
    })
}

async fn persist_github_identity(
    pool: &PgPool,
    user: UserProfile,
) -> Result<UserProfile, ApiError> {
    let provider_user_id = user.id.clone();
    let identity_user_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT user_id FROM user_identities WHERE provider = 'github' AND provider_user_id = $1",
    )
    .bind(&provider_user_id)
    .fetch_optional(pool)
    .await
    .map_err(|error| {
        tracing::error!(%error, "Could not look up GitHub identity");
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo guardar la cuenta.",
        )
    })?;

    let user_id = if let Some(user_id) = identity_user_id {
        sqlx::query(
            "UPDATE users SET display_name = $2, email = COALESCE($3, email), \
             email_verified_at = CASE WHEN $3 IS NULL THEN email_verified_at ELSE now() END, \
             updated_at = now() WHERE id = $1",
        )
        .bind(user_id)
        .bind(&user.display_name)
        .bind(user.email.as_deref())
        .execute(pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Could not update user profile");
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "No se pudo actualizar la cuenta.",
            )
        })?;
        sqlx::query(
            "UPDATE user_identities SET provider_username = $2, provider_email = $3, \
             provider_email_verified = ($3 IS NOT NULL), updated_at = now() \
             WHERE provider = 'github' AND provider_user_id = $1",
        )
        .bind(&provider_user_id)
        .bind(&user.login)
        .bind(user.email.as_deref())
        .execute(pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Could not update GitHub identity");
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "No se pudo actualizar la cuenta.",
            )
        })?;
        user_id
    } else {
        let candidate_id = Uuid::new_v4();
        let user_id = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO users (id, email, display_name, email_verified_at) \
             VALUES ($1, $2, $3, CASE WHEN $2 IS NULL THEN NULL ELSE now() END) \
             ON CONFLICT (email) DO UPDATE SET display_name = EXCLUDED.display_name, updated_at = now() \
             RETURNING id",
        )
        .bind(candidate_id)
        .bind(user.email.as_deref())
        .bind(&user.display_name)
        .fetch_one(pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Could not create user profile");
            ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "No se pudo crear la cuenta.")
        })?;
        sqlx::query(
            "INSERT INTO user_identities \
             (id, user_id, provider, provider_user_id, provider_username, provider_email, provider_email_verified) \
             VALUES ($1, $2, 'github', $3, $4, $5, $6) \
             ON CONFLICT (provider, provider_user_id) DO UPDATE \
             SET provider_username = EXCLUDED.provider_username, \
                 provider_email = EXCLUDED.provider_email, \
                 provider_email_verified = EXCLUDED.provider_email_verified, updated_at = now()",
        )
        .bind(Uuid::new_v4())
        .bind(user_id)
        .bind(&provider_user_id)
        .bind(&user.login)
        .bind(user.email.as_deref())
        .bind(user.email.is_some())
        .execute(pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Could not save GitHub identity");
            ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "No se pudo guardar la cuenta.")
        })?;
        user_id
    };

    Ok(UserProfile {
        id: user_id.to_string(),
        ..user
    })
}

pub(crate) async fn current_user(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<AuthResponse>, ApiError> {
    let user_id = authenticated_user_id(&state.pool, &headers).await?;
    let row = sqlx::query_as::<_, (String, String, String, Option<String>)>(
        "SELECT u.id::text, i.provider_username, u.display_name, u.email \
         FROM users u \
         JOIN user_identities i ON i.user_id = u.id \
         WHERE u.id = $1 AND i.provider = 'github' \
         ORDER BY i.created_at LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|error| {
        tracing::error!(%error, "Could not load authenticated user");
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo cargar la cuenta.",
        )
    })?
    .ok_or_else(|| ApiError::new(StatusCode::UNAUTHORIZED, "La sesión ya no es válida."))?;
    Ok(Json(AuthResponse {
        user: UserProfile {
            id: row.0,
            login: row.1,
            display_name: row.2,
            email: row.3,
        },
    }))
}

pub(crate) async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let token = bearer_token(&headers)?;
    let token_hash = hash_session_token(token);
    sqlx::query(
        "UPDATE sessions SET revoked_at = now() WHERE token_hash = $1 AND revoked_at IS NULL",
    )
    .bind(token_hash.as_slice())
    .execute(&state.pool)
    .await
    .map_err(|error| {
        tracing::error!(%error, "Could not revoke session");
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo cerrar la sesión.",
        )
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn authenticated_user_id(
    pool: &PgPool,
    headers: &HeaderMap,
) -> Result<Uuid, ApiError> {
    let token_hash = hash_session_token(bearer_token(headers)?);
    sqlx::query_scalar::<_, Uuid>(
        "SELECT user_id FROM sessions \
         WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(token_hash.as_slice())
    .fetch_optional(pool)
    .await
    .map_err(|error| {
        tracing::error!(%error, "Could not validate session");
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo validar la sesión.",
        )
    })?
    .ok_or_else(|| {
        ApiError::new(
            StatusCode::UNAUTHORIZED,
            "Inicia sesión con GitHub para continuar.",
        )
    })
}

fn bearer_token(headers: &HeaderMap) -> Result<&str, ApiError> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .filter(|value| value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or_else(|| ApiError::new(StatusCode::UNAUTHORIZED, "La sesión no es válida."))?;
    Ok(token)
}

fn hash_session_token(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

fn valid_github_verification_uri(uri: &str) -> bool {
    reqwest::Url::parse(uri)
        .map(|url| {
            url.scheme() == "https"
                && url.host_str() == Some("github.com")
                && url.path() == "/login/device"
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_github_device_verification_urls() {
        assert!(valid_github_verification_uri(
            "https://github.com/login/device"
        ));
        assert!(!valid_github_verification_uri(
            "http://github.com/login/device"
        ));
        assert!(!valid_github_verification_uri(
            "https://example.com/login/device"
        ));
        assert!(!valid_github_verification_uri(
            "https://github.com.evil.example/login/device"
        ));
        assert!(!valid_github_verification_uri("https://github.com/login"));
    }

    #[test]
    fn session_tokens_are_hashed_before_storage() {
        let token = "1b73a7046e66468c8ed4d6c6c44784da";
        assert_ne!(hash_session_token(token).as_slice(), token.as_bytes());
        assert_eq!(hash_session_token(token).len(), 32);
    }
}

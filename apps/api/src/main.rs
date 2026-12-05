mod assistant;
mod auth;
mod state;

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use state::AppState;
use std::{env, net::SocketAddr, str::FromStr, time::Duration};
use thiserror::Error;
use tokio::net::TcpListener as TokioTcpListener;
use tower_http::{limit::RequestBodyLimitLayer, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

struct Settings {
    bind: SocketAddr,
    database: PgConnectOptions,
    max_connections: u32,
    github_client_id: Option<String>,
    nvidia_api_key: Option<String>,
    nvidia_model: String,
}

#[derive(Debug, Error, PartialEq, Eq)]
enum SettingsError {
    #[error("DATABASE_URL is required")]
    MissingDatabaseUrl,
    #[error("DATABASE_URL must be a valid PostgreSQL connection URL")]
    InvalidDatabaseUrl,
    #[error("API_BIND must be a valid socket address")]
    InvalidBindAddress,
    #[error("DATABASE_MAX_CONNECTIONS must be an integer from 1 to 100")]
    InvalidMaxConnections,
    #[error("{0} must contain valid UTF-8")]
    InvalidEnvironmentValue(&'static str),
    #[error("NVIDIA_MODEL must contain between 1 and 128 characters")]
    InvalidNvidiaModel,
}

impl Settings {
    fn from_env() -> Result<Self, SettingsError> {
        let bind = read_env("API_BIND")?.unwrap_or_else(|| "127.0.0.1:8080".to_owned());
        let database_url = read_env("DATABASE_URL")?;
        let max_connections =
            read_env("DATABASE_MAX_CONNECTIONS")?.unwrap_or_else(|| "10".to_owned());
        let github_client_id = read_env("GITHUB_OAUTH_CLIENT_ID")?;
        let nvidia_api_key = read_env("NVIDIA_API_KEY")?;
        let nvidia_model =
            read_env("NVIDIA_MODEL")?.unwrap_or_else(|| "moonshotai/kimi-k3.1-pro".to_owned());

        Self::parse(
            &bind,
            database_url.as_deref(),
            &max_connections,
            github_client_id,
            nvidia_api_key,
            nvidia_model,
        )
    }

    fn parse(
        bind: &str,
        database_url: Option<&str>,
        max_connections: &str,
        github_client_id: Option<String>,
        nvidia_api_key: Option<String>,
        nvidia_model: String,
    ) -> Result<Self, SettingsError> {
        let bind = bind
            .parse()
            .map_err(|_| SettingsError::InvalidBindAddress)?;
        let database_url = database_url
            .filter(|value| !value.trim().is_empty())
            .ok_or(SettingsError::MissingDatabaseUrl)?;
        let database = PgConnectOptions::from_str(database_url)
            .map_err(|_| SettingsError::InvalidDatabaseUrl)?;
        let max_connections = max_connections
            .parse::<u32>()
            .ok()
            .filter(|value| (1..=100).contains(value))
            .ok_or(SettingsError::InvalidMaxConnections)?;
        if nvidia_model.trim().is_empty() || nvidia_model.chars().count() > 128 {
            return Err(SettingsError::InvalidNvidiaModel);
        }

        Ok(Self {
            bind,
            database,
            max_connections,
            github_client_id: github_client_id.filter(|value| !value.trim().is_empty()),
            nvidia_api_key: nvidia_api_key.filter(|value| !value.trim().is_empty()),
            nvidia_model,
        })
    }
}

fn read_env(name: &'static str) -> Result<Option<String>, SettingsError> {
    match env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err(SettingsError::InvalidEnvironmentValue(name)),
    }
}

#[derive(Serialize)]
struct StatusResponse {
    status: &'static str,
    version: &'static str,
}

fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/ready", get(readiness))
        .route(
            "/api/v1/auth/github/device",
            post(auth::start_github_device_flow),
        )
        .route(
            "/api/v1/auth/github/poll",
            post(auth::poll_github_device_flow),
        )
        .route("/api/v1/auth/me", get(auth::current_user))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/assistant/generate", post(assistant::generate))
        .with_state(state)
        .layer(RequestBodyLimitLayer::new(1024 * 1024))
        .layer(TraceLayer::new_for_http())
}

async fn health() -> Json<StatusResponse> {
    Json(StatusResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn readiness(State(state): State<AppState>) -> (StatusCode, Json<StatusResponse>) {
    let status = match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => (StatusCode::OK, "ready"),
        Err(_) => {
            tracing::warn!("PostgreSQL readiness probe failed");
            (StatusCode::SERVICE_UNAVAILABLE, "not_ready")
        }
    };

    (
        status.0,
        Json(StatusResponse {
            status: status.1,
            version: env!("CARGO_PKG_VERSION"),
        }),
    )
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let settings = Settings::from_env()?;
    let pool = PgPoolOptions::new()
        .max_connections(settings.max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(settings.database)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .user_agent(concat!("VibeMC/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let state = AppState {
        pool,
        http,
        github_client_id: settings.github_client_id,
        nvidia_api_key: settings.nvidia_api_key,
        nvidia_model: settings.nvidia_model,
    };
    let listener = TokioTcpListener::bind(settings.bind).await?;
    tracing::info!(address = %listener.local_addr()?, "VibeMC API listening");
    axum::serve(listener, app(state)).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
    };
    use sqlx::{postgres::PgPoolOptions, PgPool};
    use tower::ServiceExt;

    #[test]
    fn settings_require_database_url() {
        let error = Settings::parse(
            "127.0.0.1:8080",
            None,
            "10",
            None,
            None,
            "test-model".to_owned(),
        )
        .err()
        .unwrap();
        assert_eq!(error, SettingsError::MissingDatabaseUrl);
    }

    #[test]
    fn settings_reject_zero_connections() {
        let error = Settings::parse(
            "127.0.0.1:8080",
            Some("postgres://vibemc:local@127.0.0.1/vibemc"),
            "0",
            None,
            None,
            "test-model".to_owned(),
        )
        .err()
        .unwrap();
        assert_eq!(error, SettingsError::InvalidMaxConnections);
    }

    #[test]
    fn settings_reject_excessive_connections() {
        let error = Settings::parse(
            "127.0.0.1:8080",
            Some("postgres://vibemc:local@127.0.0.1/vibemc"),
            "101",
            None,
            None,
            "test-model".to_owned(),
        )
        .err()
        .unwrap();
        assert_eq!(error, SettingsError::InvalidMaxConnections);
    }

    #[tokio::test]
    async fn health_endpoint_does_not_depend_on_database_availability() {
        let pool = PgPoolOptions::new()
            .connect_lazy("postgres://vibemc:local@127.0.0.1:1/vibemc")
            .unwrap();
        let response = app(test_state(pool))
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let payload: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["status"], "ok");
        assert_eq!(payload["version"], env!("CARGO_PKG_VERSION"));
    }

    #[tokio::test]
    async fn readiness_reports_database_outage_without_leaking_details() {
        let pool = PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(100))
            .connect_lazy("postgres://vibemc:local@127.0.0.1:1/vibemc")
            .unwrap();
        let response = app(test_state(pool))
            .oneshot(
                Request::builder()
                    .uri("/api/v1/ready")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let payload: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(payload["status"], "not_ready");
        assert!(payload.get("error").is_none());
    }

    fn test_state(pool: PgPool) -> AppState {
        AppState {
            pool,
            http: reqwest::Client::new(),
            github_client_id: None,
            nvidia_api_key: None,
            nvidia_model: "test-model".to_owned(),
        }
    }
}

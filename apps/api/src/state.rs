use reqwest::Client;
use sqlx::PgPool;

#[derive(Clone)]
pub(crate) struct AppState {
    pub pool: PgPool,
    pub http: Client,
    pub github_client_id: Option<String>,
    pub nvidia_api_key: Option<String>,
    pub nvidia_model: String,
}

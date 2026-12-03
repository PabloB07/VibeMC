//! Tipos del canal IPC. Deben mantener estabilidad: el renderer (JSX) depende
//! de ellos y los cambios rompen el contrato.

use serde::{Deserialize, Serialize};

/// Cabecera de toda petición: permite versionar el protocolo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestEnvelope<T> {
    /// p. ej. "v1"
    pub protocol: String,
    /// identificador de petición para correlación.
    pub request_id: String,
    pub payload: T,
}

/// Respuesta uniforme: ok + datos, o error tipado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum ResponseEnvelope<T, E> {
    Ok { request_id: String, payload: T },
    Err { request_id: String, error: E },
}

/// Error tipado del motor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineError {
    pub code: String,
    pub message: String,
    /// ¿Puede el usuario corregirlo y reintentar?
    pub recoverable: bool,
}

/// Hallazgo de validación para la UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingPayload {
    pub severity: String,
    pub code: String,
    pub field: String,
    pub message: String,
}

/// Progreso de una operación larga (build, export).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressEvent {
    pub task_id: String,
    pub stage: String,
    /// 0..=100
    pub percent: u8,
    pub message: String,
}

/// Nombre del comando IPC permitido. La allowlist es explícita: cualquier otro
/// nombre se rechaza en el bridge del proceso principal.
pub const ALLOWED_COMMANDS: &[&str] = &[
    "config.validate",
    "config.render",
    "registry.versions",
    "registry.dependencies",
    "generate.project",
    "build.run",
    "build.cancel",
    "export.zip",
    "fs.pickDirectory",
    "fs.openPath",
];

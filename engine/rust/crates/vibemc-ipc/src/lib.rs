//! # vibemc-ipc
//! Contrato de IPC compartido (Electron ↔ Rust). Sin lógica: tipos estables.

pub mod contract;

pub use contract::{
    EngineError, FindingPayload, ProgressEvent, RequestEnvelope, ResponseEnvelope, ALLOWED_COMMANDS,
};

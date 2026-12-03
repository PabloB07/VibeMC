//! # vibemc-config
//! Modelo y validación del proyecto. Sin I/O, sin red: determinista y testeable.

pub mod identifiers;
pub mod model;
pub mod validation;

pub use identifiers::{
    ArtifactId, EnvVarRef, IdentError, JavaPackage, MavenGroupId, PluginName, SemVer,
};
pub use model::{
    Architecture, BuildOptions, BuildSystem, CacheBackend, Components, DatabaseConfig,
    DatabaseDriver, JavaVersion, Library, Platform, ProjectConfig, Repository, Utils,
};
pub use validation::{validate_config, Finding, Report, Severity};

pub const CONFIG_SCHEMA_VERSION: u32 = 1;

/// Serializa a JSON determinista (orden estable de campos: usa serde_json sobre
/// el struct, que ya es determinista).
pub fn to_json_pretty(config: &ProjectConfig) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(config)
}

pub fn from_json_str(s: &str) -> Result<ProjectConfig, serde_json::Error> {
    serde_json::from_str(s)
}

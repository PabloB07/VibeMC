//! # vibemc-compat
//! Registro de compatibilidad y comprobaciones de un proyecto contra datos
//! oficiales verificados. Sin datos inventados: lo no verificado bloquea.

pub mod check;
pub mod registry;

pub use check::check_compatibility;
pub use registry::{
    CompatibilityRegistry, MavenArtifact, PlatformEntry, PlatformRelease, RegistryError, SourceRef,
    SupportStatus,
};
pub use vibemc_config::{Finding, Report, Severity};

/// Ruta por defecto del registro dentro del repositorio (para el CLI y tests).
pub fn default_registry_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../generator/compatibility/registry.json")
        .canonicalize()
        .unwrap_or_else(|_| {
            std::path::Path::new("generator/compatibility/registry.json").to_path_buf()
        })
}

/// Carga el registro embebido (compilado en el binario, sin I/O).
pub fn embedded_registry() -> Result<CompatibilityRegistry, RegistryError> {
    let raw = registry::CompatibilityRegistry::embedded();
    let registry: CompatibilityRegistry =
        serde_json::from_slice(raw).map_err(|e| RegistryError::Parse(e.to_string()))?;
    registry.validate()?;
    Ok(registry)
}

/// JSON del registro embebido.
pub fn embedded_json() -> &'static [u8] {
    registry::CompatibilityRegistry::embedded()
}

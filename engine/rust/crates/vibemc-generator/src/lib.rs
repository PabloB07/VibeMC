//! # vibemc-generator
//! Motor generador: proyecto Java completo (fuentes, build, descriptor, docs)
//! a partir de un `ProjectConfig` validado contra el registro de compatibilidad.

pub mod catalog;
pub mod context;
pub mod generate;
pub mod templates;
pub mod templates_java;

pub use catalog::{
    Artifact, CatalogError, DependencyCatalog, DependencyEntry, PlatformApi, Repository,
    ToolchainEntry,
};
pub use context::{LibraryEntry, ProjectContext};
pub use generate::{
    embedded_catalog, embedded_registry, generate, preview_compatibility, safe_path_under,
    GenerateError, GeneratedFile, GenerationReport,
};

/// Versión del paquete de plantillas incorporado.
pub const TEMPLATE_PACK_VERSION: &str = "1.0.0";

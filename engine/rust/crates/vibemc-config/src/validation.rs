//! Validaciones de nivel de modelo (sin red, sin I/O).
//!
//! Las validaciones de compatibilidad (versión de Minecraft vs JDK, API del
//! servidor, dependencias) viven en `vibemc-compat`, porque consultan registro.

use super::identifiers::{ArtifactId, IdentError, JavaPackage, MavenGroupId, PluginName, SemVer};
use super::model::*;
use std::fmt;

/// Hallazgo de validación. `code` es estable para el UI; `message` para humanos.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
    pub code: String,
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "error"),
            Severity::Warning => write!(f, "warning"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub findings: Vec<(Severity, Finding)>,
}

impl Report {
    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|(sev, _)| *sev == Severity::Error)
            .map(|(_, f)| f)
    }
    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|(sev, _)| *sev == Severity::Warning)
            .map(|(_, f)| f)
    }
    pub fn is_ok(&self) -> bool {
        self.findings.iter().all(|(sev, _)| *sev != Severity::Error)
    }
    fn error(&mut self, code: &str, field: &str, message: impl Into<String>) {
        self.findings.push((
            Severity::Error,
            Finding {
                code: code.to_owned(),
                field: field.to_owned(),
                message: message.into(),
            },
        ));
    }
    fn warn(&mut self, code: &str, field: &str, message: impl Into<String>) {
        self.findings.push((
            Severity::Warning,
            Finding {
                code: code.to_owned(),
                field: field.to_owned(),
                message: message.into(),
            },
        ));
    }
}

fn ident_field_error(field: &str, err: IdentError) -> (Severity, Finding) {
    (
        Severity::Error,
        Finding {
            code: format!(
                "identifier_{}",
                match err {
                    IdentError::Empty => "empty",
                    IdentError::TooLong { .. } => "too_long",
                    IdentError::InvalidChars => "invalid_chars",
                    IdentError::TooFewSegments => "too_few_segments",
                    IdentError::Reserved => "reserved",
                }
            ),
            field: field.to_owned(),
            message: format!("{field}: {err}"),
        },
    )
}

/// Reglas de modelo puras: identificadores, coherencia de opciones, señales de
/// configuramos que el generador no sabría materializar.
pub fn validate_config(config: &ProjectConfig) -> Report {
    let mut report = Report::default();

    // --- identificadores (validados en la construcción, pero se re-chequean) ---
    if let Err(e) = MavenGroupId::parse(config.group.as_str()) {
        let (sev, f) = ident_field_error("group", e);
        report.findings.push((sev, f));
    }
    if let Err(e) = ArtifactId::parse(config.artifact.as_str()) {
        let (sev, f) = ident_field_error("artifact", e);
        report.findings.push((sev, f));
    }
    if let Err(e) = JavaPackage::parse(config.package.as_str()) {
        let (sev, f) = ident_field_error("package", e);
        report.findings.push((sev, f));
    }
    if let Err(e) = PluginName::parse(config.name.as_str()) {
        let (sev, f) = ident_field_error("name", e);
        report.findings.push((sev, f));
    }
    if let Err(e) = SemVer::parse(config.version.as_str()) {
        let (sev, f) = ident_field_error("version", e);
        report.findings.push((sev, f));
    }

    // --- esquema ---
    if config.schema_version != ProjectConfig::SCHEMA_VERSION {
        report.error(
            "schema_version_unsupported",
            "schema_version",
            format!(
                "versión de esquema {} no soportada (esperada {})",
                config.schema_version,
                ProjectConfig::SCHEMA_VERSION
            ),
        );
    }

    // --- descripción ---
    if config.description.len() > 500 {
        report.error(
            "description_too_long",
            "description",
            "máximo 500 caracteres",
        );
    }
    if config.description.trim().is_empty() {
        report.warn(
            "description_empty",
            "description",
            "añade una descripción visible en plugin.yml",
        );
    }

    // --- autores ---
    for (i, author) in config.authors.iter().enumerate() {
        if author.trim().len() > 64 || author.contains('\n') {
            report.error("author_invalid", &format!("authors[{i}]"), "autor inválido");
        }
    }

    // --- librerías duplicadas o en conflicto ---
    let mut seen: Vec<Library> = Vec::new();
    for lib in &config.libraries {
        if seen.contains(lib) {
            report.error(
                "library_duplicate",
                "libraries",
                format!("{} repetida", lib.id()),
            );
        }
        seen.push(*lib);
    }
    let pairs: &[(Library, Library, &str, &str)] = &[
        (
            Library::PlaceholderApi,
            Library::MiniMessage,
            "library_conflict",
            "PlaceholderAPI ya incluye MiniMessage para sus placeholders; elegir una sola fuente de marcado",
        ),
        (
            Library::HikariCp,
            Library::Configurate,
            "library_incompatible",
            "Configurate no aporta pooling; usa HikariCP para conexiones",
        ),
    ];
    for (a, b, code, msg) in pairs {
        if config.libraries.contains(a) && config.libraries.contains(b) {
            report.warn(code, "libraries", *msg);
        }
    }

    // --- base de datos coherente con componentes ---
    if config.database.driver != DatabaseDriver::None && !config.components.database_manager {
        report.error(
            "database_without_manager",
            "components.database_manager",
            "se eligió base de datos pero no está activo el gestor de base de datos",
        );
    }
    if config.database.driver == DatabaseDriver::None && config.components.database_manager {
        report.error(
            "manager_without_database",
            "database.driver",
            "el gestor de base de datos está activo sin motor seleccionado",
        );
    }
    if config.database.cache != CacheBackend::None && !config.components.cache_manager {
        report.error(
            "cache_without_manager",
            "components.cache_manager",
            "se eligió caché sin gestor de caché activo",
        );
    }
    if config.database.cache == CacheBackend::Redis
        && config.database.driver == DatabaseDriver::None
    {
        report.warn(
            "redis_without_relational",
            "database",
            "Redis es caché, no sustituto de la base relacional; selecciona un motor relacional",
        );
    }
    if config.database.driver != DatabaseDriver::None && !config.database.pooling {
        report.warn(
            "pooling_disabled",
            "database.pooling",
            "se recomienda pooling (HikariCP) para conexiones de BD",
        );
    }

    // credenciales: referencias a entorno, nunca valores inline
    for (key, env_ref) in &config.database.credentials_env {
        if env_ref.as_str().starts_with("VIBEMC_INTERNAL") {
            report.error(
                "credential_env_reserved",
                &format!("database.credentials_env.{key}"),
                "prefijo VIBEMC_INTERNAL reservado por la aplicación",
            );
        }
    }

    // --- Java ---
    if config.build.java_version.requires_acknowledgement() {
        report.error(
            "java_future_unacknowledged",
            "build.java_version",
            "una versión futura de Java debe marcarse como reconocida explícitamente",
        );
    }
    let java_major = config.build.java_version.major();
    if java_major < 21 {
        report.error(
            "java_too_old",
            "build.java_version",
            format!("Java {java_major} no está soportado; mínimo Java 21"),
        );
    }
    if java_major > 25 {
        report.warn(
            "java_newer_than_latest_lts",
            "build.java_version",
            format!("Java {java_major} supera la última LTS verificada (25); requiere verificación del servidor"),
        );
    }

    // --- shading/relocation sin librerías empaquetables ---
    if config.build.shading && config.libraries.is_empty() {
        report.warn(
            "shading_without_libraries",
            "build.shading",
            "shading activo sin librerías que empaquetar",
        );
    }
    if config.build.relocation && !config.build.shading {
        report.error(
            "relocation_without_shading",
            "build.relocation",
            "la reubicación requiere shading activo",
        );
    }

    // --- repositorios del usuario ---
    for (i, repo) in config.build.repositories.iter().enumerate() {
        if repo.url.trim().is_empty() {
            report.error(
                "repository_url_empty",
                &format!("build.repositories[{i}].url"),
                "URL vacía",
            );
        } else if !repo.url.starts_with("https://") {
            report.error(
                "repository_not_https",
                &format!("build.repositories[{i}].url"),
                "solo se permiten repositorios HTTPS",
            );
        }
        if repo.name.trim().is_empty() {
            report.error(
                "repository_name_empty",
                &format!("build.repositories[{i}].name"),
                "nombre vacío",
            );
        }
    }

    // --- arquitecturas con requisitos ---
    if config.architecture.uses_nms() && config.platform.uses_paper_api() {
        report.warn(
            "nms_on_api_platform",
            "architecture",
            "NMS requiere versión exacta de servidor: se validará compatibilidad por build",
        );
    }
    if config.architecture.uses_nms() && config.build.system != BuildSystem::GradleKotlinDsl {
        report.error(
            "nms_requires_gradle",
            "build.system",
            "NMS requiere Gradle Kotlin DSL y Paperweight Userdev; Maven no está soportado",
        );
    }
    if config.architecture == Architecture::MultiVersion && config.libraries.is_empty() {
        report.warn(
            "multiversion_libraryless",
            "architecture",
            "multi-versión suele necesitar al menos un adapter (p. ej. packetevents)",
        );
    }

    report
}

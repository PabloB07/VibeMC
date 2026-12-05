//! Orquestación de la generación: valida, comprueba compatibilidad, renderiza
//! y escribe en disco con protección contra path traversal.

use std::path::{Component, Path, PathBuf};
use vibemc_compat::{check_compatibility, CompatibilityRegistry, Report, Severity};
use vibemc_config::ProjectConfig;
use vibemc_template::apply_pack;

use super::catalog::DependencyCatalog;
use super::context::{LibraryEntry, ProjectContext};
use super::templates;
use super::templates_java;

#[derive(Debug, thiserror::Error)]
pub enum GenerateError {
    #[error("versión de Minecraft {minecraft} no registrada para esta plataforma")]
    VersionUnknown { minecraft: String },
    #[error("falta la coordenada Maven de la API del servidor; no se puede generar una dependencia inventada")]
    MissingApiArtifact,
    #[error("la release seleccionada no tiene un dev bundle NMS verificado")]
    MissingNmsBundle,
    #[error("la coordenada {gav} no está verificada")]
    ApiArtifactUnresolved { gav: String },
    #[error("librerías sin coordenada verificada: {ids:?}")]
    UnverifiedLibraries { ids: Vec<String> },
    #[error("falta el repositorio de la plataforma {platform}")]
    MissingRepository { platform: String },
    #[error("error de serialización: {0}")]
    Serialization(String),
    #[error("plantilla inválida: {0}")]
    Template(#[from] vibemc_template::TemplateError),
    #[error("ruta insegura generada: {0}")]
    UnsafePath(String),
    #[error("error de E/S: {0}")]
    Io(String),
}

/// Resultado de una generación.
#[derive(Debug, Clone)]
pub struct GenerationReport {
    pub files: Vec<GeneratedFile>,
    pub compatibility: Report,
    pub context: ProjectContext,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub path: String,
    pub bytes: usize,
    pub executable: bool,
}

/// Comprueba compatibilidad sin generar nada (para la UI en tiempo real).
pub fn preview_compatibility(config: &ProjectConfig, registry: &CompatibilityRegistry) -> Report {
    let mut model_report = vibemc_config::validate_config(config);
    let compat = check_compatibility(config, registry);
    for (severity, finding) in compat.findings {
        model_report.findings.push((severity, finding));
    }
    model_report
}

/// Comprueba que una ruta generada es relativa a `root` y no escapa de él.
/// Devuelve la ruta absoluta segura.
pub fn safe_path_under(route: &str, root: impl AsRef<Path>) -> Result<PathBuf, GenerateError> {
    check_unsafe(route, root.as_ref())
}

fn check_unsafe(route: &str, root: &Path) -> Result<PathBuf, GenerateError> {
    let path = Path::new(route);
    if path.is_absolute() {
        return Err(GenerateError::UnsafePath(route.to_owned()));
    }
    let mut safe = root.to_path_buf();
    for component in path.components() {
        match component {
            Component::Normal(part) => safe.push(part),
            Component::CurDir => {}
            _ => return Err(GenerateError::UnsafePath(route.to_owned())),
        }
    }
    Ok(safe)
}

/// Genera el proyecto completo en `output_dir`.
pub fn generate(
    config: &ProjectConfig,
    registry: &CompatibilityRegistry,
    catalog: &DependencyCatalog,
    output_dir: impl AsRef<Path>,
) -> Result<GenerationReport, GenerateError> {
    let output_dir = output_dir.as_ref();
    let ctx = ProjectContext::build(config, registry, catalog)?;
    let ctx_value =
        serde_json::to_value(&ctx).map_err(|e| GenerateError::Serialization(e.to_string()))?;

    let mut template_files = templates::project_files(&ctx);
    template_files.extend(templates_java::java_files(&ctx));
    let rendered = apply_pack(
        &vibemc_template::TemplatePack {
            id: format!("{}-{}", config.platform.id(), config.architecture.id()),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            description: "pack del generador VibeMC".to_owned(),
            files: template_files,
        },
        &ctx_value,
    )?;

    let report = preview_compatibility(config, registry);
    if !report.is_ok() {
        // no escribir nada medio generado: el llamante debe corregir primero.
        return Err(GenerateError::Io(format!(
            "compatibilidad no superada: {} errores",
            report
                .findings
                .iter()
                .filter(|(s, _)| *s == Severity::Error)
                .count()
        )));
    }

    std::fs::create_dir_all(output_dir)
        .map_err(|e| GenerateError::Io(format!("{}: {e}", output_dir.display())))?;

    let mut files = Vec::new();
    for rendered_file in &rendered {
        let target = check_unsafe(&rendered_file.path, output_dir)?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| GenerateError::Io(format!("{}: {e}", parent.display())))?;
        }
        std::fs::write(&target, rendered_file.content.as_bytes())
            .map_err(|e| GenerateError::Io(format!("{}: {e}", target.display())))?;
        #[cfg(unix)]
        if rendered_file.executable {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
        }
        files.push(GeneratedFile {
            path: rendered_file.path.clone(),
            bytes: rendered_file.content.len(),
            executable: rendered_file.executable,
        });
    }

    Ok(GenerationReport {
        files,
        compatibility: report,
        context: ctx,
    })
}

/// Catálogo embebido (mismo patrón que el registro).
pub fn embedded_catalog() -> DependencyCatalog {
    DependencyCatalog::from_embedded().expect("catálogo embebido válido")
}

/// Registro embebido.
pub fn embedded_registry() -> CompatibilityRegistry {
    vibemc_compat::embedded_registry().expect("registro embebido válido")
}

/// Referencia a librerías seleccionadas (para tests y UI).
pub type SelectedLibraries = Vec<LibraryEntry>;

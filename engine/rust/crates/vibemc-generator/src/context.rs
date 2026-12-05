//! Contexto de plantillas: proyección serializable del proyecto + veredicto
//! de compatibilidad, para que las plantillas tomen decisiones declarativas.

use super::catalog::{DependencyCatalog, DependencyEntry};
use std::collections::HashSet;
use vibemc_compat::CompatibilityRegistry;
use vibemc_config::ProjectConfig;

#[derive(Debug, Clone, serde::Serialize)]
pub struct LibraryEntry {
    pub id: String,
    pub group: String,
    pub artifact: String,
    pub version: String,
    pub gav: String,
    pub annotation_processor: bool,
    pub third_party: bool,
    pub repository: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProjectContext {
    pub build_system_gradle: bool,
    pub build_system_maven: bool,
    /// Banderas de librería para plantillas (Handlebars no indexa arrays por nombre).
    pub libraries_flags: serde_json::Value,
    /// Banderas de utilidades para plantillas.
    pub utils_flags: serde_json::Value,
    /// Banderas de componentes para plantillas.
    pub components_flags: serde_json::Value,
    pub name: String,
    pub description: String,
    pub version: String,
    pub group: String,
    pub artifact: String,
    pub package: String,
    pub package_path: String,
    pub main_class: String,
    pub main_class_fqn: String,
    pub platform: String,
    pub platform_is_paper_family: bool,
    pub regionized: bool,
    pub minecraft_version: String,
    pub platform_build: Option<String>,
    pub java_version: u8,
    pub java_future_acknowledged: bool,
    pub architecture: String,
    pub multi_module: bool,
    pub components: serde_json::Value,
    pub utils: serde_json::Value,
    pub libraries: Vec<LibraryEntry>,
    pub database: serde_json::Value,
    pub build_system: String,
    pub repositories: Vec<serde_json::Value>,
    pub api_artifact: serde_json::Value,
    pub api_repository: serde_json::Value,
    pub platform_specific_api: Option<serde_json::Value>,
    pub shading: bool,
    pub relocation: bool,
    pub relocation_prefix: String,
    pub gradle_version: String,
    pub authors: Vec<String>,
    pub website: Option<String>,
    pub verified_at: String,
    pub output_directory: String,
    pub depends_on_paperweight: bool,
    pub paperweight_plugin_version: String,
    pub paper_dev_bundle_version: String,
    pub paperweight_reobf: bool,
    pub jitpack_required: bool,
}

impl ProjectContext {
    /// Construye el contexto; falla si la coordenada de API no está verificada.
    pub fn build(
        config: &ProjectConfig,
        registry: &CompatibilityRegistry,
        catalog: &DependencyCatalog,
    ) -> Result<Self, super::GenerateError> {
        let release = registry
            .find_release(config.platform, &config.minecraft_version)
            .ok_or_else(|| super::GenerateError::VersionUnknown {
                minecraft: config.minecraft_version.clone(),
            })?;
        let api = release
            .api_artifact
            .clone()
            .ok_or(super::GenerateError::MissingApiArtifact)?;
        if !api.is_fully_verified() {
            return Err(super::GenerateError::ApiArtifactUnresolved { gav: api.gav() });
        }
        let paper_dev_bundle_version = api
            .version
            .clone()
            .ok_or_else(|| super::GenerateError::ApiArtifactUnresolved { gav: api.gav() })?;

        let (resolved, unresolved) = catalog.resolve(
            &config
                .libraries
                .iter()
                .map(|l| l.id().to_owned())
                .collect::<Vec<_>>(),
        );
        if !unresolved.is_empty() {
            return Err(super::GenerateError::UnverifiedLibraries { ids: unresolved });
        }
        let library_entry = |e: &DependencyEntry| LibraryEntry {
            id: e.id.clone(),
            group: e
                .artifact
                .as_ref()
                .map(|a| a.group.clone())
                .unwrap_or_default(),
            artifact: e
                .artifact
                .as_ref()
                .map(|a| a.artifact.clone())
                .unwrap_or_default(),
            version: e
                .artifact
                .as_ref()
                .and_then(|a| a.version.clone())
                .unwrap_or_default(),
            gav: e.artifact.as_ref().map(|a| a.gav()).unwrap_or_default(),
            annotation_processor: e.annotation_processor,
            third_party: e.is_third_party(),
            repository: e.repository.clone(),
        };
        let libraries: Vec<LibraryEntry> = resolved.iter().copied().map(library_entry).collect();

        let component_json = serde_json::to_value(&config.components)
            .map_err(|e| super::GenerateError::Serialization(e.to_string()))?;
        let util_json = serde_json::to_value(&config.utils)
            .map_err(|e| super::GenerateError::Serialization(e.to_string()))?;
        let db_json = serde_json::to_value(&config.database)
            .map_err(|e| super::GenerateError::Serialization(e.to_string()))?;

        let package_path = config.package.as_path();
        // La clase principal siempre termina en "Plugin": coincide con el
        // naming de Bukkit/Paper y evita choques con clases del plugin.
        let main_class = format!(
            "{}Plugin",
            config.package.default_main_class(config.name.as_str())
        );
        let main_class_fqn = format!("{}.{}", config.package, main_class);

        let api_repository = catalog
            .platform_api(config.platform.id())
            .and_then(|p| p.repository.clone())
            .ok_or_else(|| super::GenerateError::MissingRepository {
                platform: config.platform.id().to_owned(),
            })?;

        let nms_bundle = release.nms_dev_bundle.as_ref().filter(|bundle| {
            bundle.get("available").and_then(|value| value.as_bool()) == Some(true)
        });
        if config.architecture.uses_nms() && nms_bundle.is_none() {
            return Err(super::GenerateError::MissingNmsBundle);
        }
        let platform_specific = nms_bundle
            .and_then(|bundle| bundle.get("plugin").and_then(|value| value.as_str()))
            .map(|plugin| {
                serde_json::json!({
                    "plugin": plugin,
                    "version": nms_bundle.and_then(|bundle| bundle.get("version")).cloned().unwrap_or(serde_json::Value::Null),
                })
            });
        let paperweight_plugin_version = nms_bundle
            .and_then(|bundle| bundle.get("version"))
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_owned();

        let gradle_version = catalog.gradle_version().unwrap_or("9.9.3").to_owned();

        // Dependencia de bstats cuando se piden métricas (coordenada verificada).
        let mut libraries = libraries;
        if config.components.metrics {
            match catalog.library("bstats") {
                Some(entry)
                    if entry
                        .artifact
                        .as_ref()
                        .is_some_and(super::catalog::Artifact::is_verified) =>
                {
                    libraries.push(library_entry(entry));
                }
                _ => {
                    return Err(super::GenerateError::UnverifiedLibraries {
                        ids: vec!["bstats".to_owned()],
                    })
                }
            }
        }

        let mut repository_urls = HashSet::new();
        let mut repositories = Vec::new();
        for repository in &config.build.repositories {
            if repository_urls.insert(repository.url.clone()) {
                repositories.push(serde_json::json!({
                    "name": repository.name,
                    "url": repository.url,
                }));
            }
        }
        for library in &libraries {
            let Some(url) = library.repository.as_deref() else {
                continue;
            };
            if matches!(
                url,
                "https://repo1.maven.org/maven2"
                    | "https://repo.maven.apache.org/maven2"
                    | "https://jitpack.io"
            ) {
                continue;
            }
            if repository_urls.insert(url.to_owned()) {
                repositories.push(serde_json::json!({
                    "name": format!("library-{}", library.id),
                    "url": url,
                }));
            }
        }

        Ok(Self {
            build_system_gradle: matches!(
                config.build.system,
                vibemc_config::BuildSystem::GradleKotlinDsl
            ),
            build_system_maven: matches!(config.build.system, vibemc_config::BuildSystem::Maven),
            libraries_flags: {
                let mut map = serde_json::Map::new();
                for library in &config.libraries {
                    map.insert(library.id().to_owned(), serde_json::Value::Bool(true));
                }
                serde_json::Value::Object(map)
            },
            utils_flags: util_json.clone(),
            components_flags: component_json.clone(),
            relocation_prefix: format!("{}.shaded", config.package.as_str()),
            jitpack_required: libraries
                .iter()
                .any(|l| l.repository.as_deref() == Some("https://jitpack.io")),
            depends_on_paperweight: config.architecture.uses_nms(),
            paperweight_plugin_version,
            paper_dev_bundle_version,
            paperweight_reobf: config.architecture.uses_nms()
                && !config.minecraft_version.starts_with("26."),
            name: config.name.as_str().to_owned(),
            description: config.description.clone(),
            version: config.version.as_str().to_owned(),
            group: config.group.as_str().to_owned(),
            artifact: config.artifact.as_str().to_owned(),
            package: config.package.as_str().to_owned(),
            package_path,
            main_class,
            main_class_fqn,
            platform: config.platform.id().to_owned(),
            platform_is_paper_family: config.platform.uses_paper_api(),
            regionized: config.platform.is_regionized(),
            minecraft_version: config.minecraft_version.clone(),
            platform_build: config.platform_build.clone(),
            java_version: config.build.java_version.major(),
            java_future_acknowledged: matches!(
                config.build.java_version,
                vibemc_config::JavaVersion::Future {
                    acknowledged_future: true,
                    ..
                }
            ),
            architecture: config.architecture.id().to_owned(),
            multi_module: config.architecture.is_multi_module(),
            components: component_json,
            utils: util_json,
            libraries,
            database: db_json,
            build_system: match config.build.system {
                vibemc_config::BuildSystem::GradleKotlinDsl => "gradle_kotlin_dsl",
                vibemc_config::BuildSystem::Maven => "maven",
            }
            .to_owned(),
            repositories,
            api_artifact: serde_json::json!({
                "group": api.group,
                "artifact": api.artifact,
                "version": api.version,
                "gav": api.gav(),
            }),
            api_repository: serde_json::json!(api_repository),
            platform_specific_api: platform_specific,
            shading: config.build.shading,
            relocation: config.build.relocation,
            gradle_version,
            authors: config.authors.clone(),
            website: config.website.clone(),
            verified_at: registry.generated_at.clone(),
            output_directory: if config.architecture.is_multi_module() {
                match config.build.system {
                    vibemc_config::BuildSystem::GradleKotlinDsl => {
                        "modules/plugin/build/libs".to_owned()
                    }
                    vibemc_config::BuildSystem::Maven => "modules/plugin/target".to_owned(),
                }
            } else {
                config.build.output_directory.clone()
            },
        })
    }
}

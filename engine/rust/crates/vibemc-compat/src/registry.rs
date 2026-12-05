//! Version Compatibility Registry.
//!
//! Datos generados desde fuentes oficiales (`generator/compatibility/registry.json`,
//! ver `scripts/build-registry.py`). Si falta un mínimo Java propio de la
//! plataforma, solo se acepta una inferencia explícita y se reporta una
//! advertencia; sin mínimo verificado ni inferido, se mantiene fail-closed.

use std::collections::BTreeMap;
use std::path::Path;
use vibemc_config::Platform;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SupportStatus {
    Supported,
    Unsupported,
    Unknown,
}

impl SupportStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            SupportStatus::Supported => "supported",
            SupportStatus::Unsupported => "unsupported",
            SupportStatus::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MavenArtifact {
    pub group: String,
    pub artifact: String,
    #[serde(default)]
    pub version: Option<String>,
}

impl MavenArtifact {
    /// `group:artifact:version`, o `group:artifact:<sin resolver>` si falta.
    pub fn gav(&self) -> String {
        match &self.version {
            Some(v) => format!("{}:{}:{}", self.group, self.artifact, v),
            None => format!("{}:{}:<sin resolver>", self.group, self.artifact),
        }
    }
    pub fn is_fully_verified(&self) -> bool {
        self.version.as_ref().is_some_and(|v| !v.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlatformRelease {
    pub minecraft_version: String,
    #[serde(default)]
    pub platform_version: String,
    #[serde(default)]
    pub latest_build: Option<u32>,
    pub java_minimum: Option<u8>,
    #[serde(default)]
    pub java_source: Option<String>,
    #[serde(default)]
    pub java_minimum_inferred: Option<u8>,
    #[serde(default)]
    pub java_inference_basis: Option<String>,
    #[serde(default)]
    pub support_end: Option<String>,
    pub support_status: SupportStatus,
    #[serde(default)]
    pub api_artifact: Option<MavenArtifact>,
    #[serde(default)]
    pub nms_dev_bundle: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlatformEntry {
    pub platform: String,
    #[serde(default)]
    pub official_api: Option<String>,
    #[serde(default)]
    pub maven_repository: Option<String>,
    #[serde(default)]
    pub api_artifact: Option<MavenArtifact>,
    #[serde(default)]
    pub uses_paper_api: bool,
    #[serde(default)]
    pub regionized_threading: bool,
    pub releases: Vec<PlatformRelease>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SourceRef {
    pub id: String,
    pub url: String,
    pub kind: String,
    pub accessed_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompatibilityRegistry {
    pub schema_version: u32,
    pub generated_at: String,
    #[serde(default)]
    pub policy: BTreeMap<String, serde_json::Value>,
    pub sources: Vec<SourceRef>,
    pub platforms: Vec<PlatformEntry>,
}

#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
    #[error("no se pudo leer el registro: {0}")]
    Io(String),
    #[error("JSON inválido en el registro: {0}")]
    Parse(String),
    #[error("plataforma {0} desconocida; registrar en el registro de compatibilidad")]
    UnknownPlatform(String),
    #[error("versión de esquema {0} no soportada (esperada 1)")]
    UnsupportedSchema(u32),
}

impl CompatibilityRegistry {
    /// Carga desde disco. El JSON se valida contra el esquema interno.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, RegistryError> {
        let path = path.as_ref();
        let raw = std::fs::read_to_string(path)
            .map_err(|e| RegistryError::Io(format!("{path:?}: {e}")))?;
        let registry: Self = serde_json::from_str(&raw)
            .map_err(|e| RegistryError::Parse(format!("{path:?}: {e}")))?;
        registry.validate()?;
        Ok(registry)
    }

    /// El registry se incrusta por conveniencia para tests y consumidores sin I/O.
    pub fn embedded() -> &'static [u8] {
        include_bytes!("../../../../../generator/compatibility/registry.json")
    }

    pub fn validate(&self) -> Result<(), RegistryError> {
        if self.schema_version != 1 {
            return Err(RegistryError::UnsupportedSchema(self.schema_version));
        }
        if self.generated_at.len() != 10 {
            return Err(RegistryError::Parse(format!(
                "generated_at no tiene formato YYYY-MM-DD: {}",
                self.generated_at
            )));
        }
        for platform in &self.platforms {
            if platform.releases.is_empty() {
                return Err(RegistryError::Parse(format!(
                    "plataforma {} sin releases",
                    platform.platform
                )));
            }
            for release in &platform.releases {
                if release.minecraft_version.trim().is_empty() {
                    return Err(RegistryError::Parse(
                        "release sin minecraft_version".to_owned(),
                    ));
                }
                // Los datos vienen de fuente oficial: no se re-interpretan. Solo se exige
                // coherencia interna (el mínimo declarado debe ser un entero
                // positivo; el resto de reglas las aplica el modelo).
                if let Some(java) = release.java_minimum {
                    if java < 1 {
                        return Err(RegistryError::Parse(format!(
                            "java_minimum {} inválido para {}",
                            java, release.minecraft_version
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn platform(&self, platform: Platform) -> Option<&PlatformEntry> {
        self.platforms.iter().find(|p| p.platform == platform.id())
    }

    pub fn find_release(&self, platform: Platform, minecraft: &str) -> Option<&PlatformRelease> {
        self.platform(platform)?
            .releases
            .iter()
            .find(|r| r.minecraft_version == minecraft)
    }

    /// Versiones de Minecraft que el registro conoce para una plataforma.
    pub fn known_versions(&self, platform: Platform) -> Vec<&str> {
        self.platform(platform)
            .map(|p| {
                p.releases
                    .iter()
                    .map(|r| r.minecraft_version.as_str())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Versiones soportadas oficialmente (support_status == supported).
    pub fn supported_versions(&self, platform: Platform) -> Vec<&str> {
        self.platform(platform)
            .map(|p| {
                p.releases
                    .iter()
                    .filter(|r| r.support_status == SupportStatus::Supported)
                    .map(|r| r.minecraft_version.as_str())
                    .collect()
            })
            .unwrap_or_default()
    }
}

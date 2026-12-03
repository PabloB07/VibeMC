//! Catálogo de dependencias verificado (lectura de
//! `generator/compatibility/dependencies.json`).

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Artifact {
    pub group: String,
    pub artifact: String,
    #[serde(default)]
    pub version: Option<String>,
}

impl Artifact {
    pub fn gav(&self) -> String {
        match &self.version {
            Some(v) => format!("{}:{}:{}", self.group, self.artifact, v),
            None => format!("{}:{}", self.group, self.artifact),
        }
    }
    pub fn is_verified(&self) -> bool {
        self.version.as_ref().is_some_and(|v| !v.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Repository {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DependencyEntry {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub repo_kind: Option<String>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub annotation_processor: bool,
}

impl DependencyEntry {
    /// true si requiere un repositorio de terceros (p. ej. JitPack).
    pub fn is_third_party(&self) -> bool {
        self.repo_kind.as_deref() == Some("third_party")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlatformApi {
    pub platform: String,
    #[serde(default)]
    pub artifact: Option<Artifact>,
    #[serde(default)]
    pub repository: Option<Repository>,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ToolchainEntry {
    pub id: String,
    #[serde(default)]
    pub distribution: Option<String>,
    #[serde(default)]
    pub plugin: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub min_for_jdk25: Option<String>,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DependencyCatalog {
    pub schema_version: u32,
    pub verified_at: String,
    pub policy: String,
    pub platform_apis: Vec<PlatformApi>,
    pub libraries: Vec<DependencyEntry>,
    pub toolchains: Vec<ToolchainEntry>,
    #[serde(default)]
    pub junit: Option<serde_json::Value>,
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("no se pudo leer el catálogo: {0}")]
    Io(String),
    #[error("JSON inválido en el catálogo: {0}")]
    Parse(String),
    #[error("versión de esquema {0} no soportada (esperada 1)")]
    UnsupportedSchema(u32),
}

impl DependencyCatalog {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, CatalogError> {
        let path = path.as_ref();
        let raw = std::fs::read_to_string(path)
            .map_err(|e| CatalogError::Io(format!("{path:?}: {e}")))?;
        let catalog: Self = serde_json::from_str(&raw)
            .map_err(|e| CatalogError::Parse(format!("{path:?}: {e}")))?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn embedded() -> &'static [u8] {
        include_bytes!("../../../../../generator/compatibility/dependencies.json")
    }

    pub fn from_embedded() -> Result<Self, CatalogError> {
        let catalog: Self = serde_json::from_slice(Self::embedded())
            .map_err(|e| CatalogError::Parse(e.to_string()))?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn validate(&self) -> Result<(), CatalogError> {
        if self.schema_version != 1 {
            return Err(CatalogError::UnsupportedSchema(self.schema_version));
        }
        if self.verified_at.len() != 10 {
            return Err(CatalogError::Parse(format!(
                "verified_at no tiene formato YYYY-MM-DD: {}",
                self.verified_at
            )));
        }
        Ok(())
    }

    pub fn library(&self, id: &str) -> Option<&DependencyEntry> {
        self.libraries.iter().find(|l| l.id == id)
    }

    pub fn platform_api(&self, platform: &str) -> Option<&PlatformApi> {
        self.platform_apis.iter().find(|p| p.platform == platform)
    }

    /// Dependencias resueltas (verificadas) para una selección de librerías.
    /// `unresolved` contiene los ids sin coordenada verificada.
    pub fn resolve(&self, selected: &[String]) -> (Vec<&DependencyEntry>, Vec<String>) {
        let mut resolved = Vec::new();
        let mut unresolved = Vec::new();
        for id in selected {
            match self.library(id) {
                Some(entry) if entry.artifact.as_ref().is_some_and(Artifact::is_verified) => {
                    resolved.push(entry)
                }
                _ => unresolved.push(id.clone()),
            }
        }
        (resolved, unresolved)
    }

    pub fn toolchain(&self, id: &str) -> Option<&ToolchainEntry> {
        self.toolchains.iter().find(|t| t.id == id)
    }

    /// Versión de Gradle verificada, o None si no está registrada.
    pub fn gradle_version(&self) -> Option<&str> {
        self.toolchain("gradle")
            .and_then(|t| t.distribution.as_deref())
    }

    pub fn plugin(&self, id: &str) -> Option<(&str, &str)> {
        self.toolchain(id)
            .and_then(|t| t.plugin.as_deref().zip(t.version.as_deref()))
    }
}

//! Tipos de identificador validados (Maven, Java, Minecraft).
//!
//! Regla de diseño: un `ProjectConfig` solo puede construirse con identificadores
//! válidos, por lo que el generador nunca recibe basura del configurador.
//! No usamos `regex`: los validadores son a mano para mantener compilación
//! rápida y mensajes de error accionables.

use std::fmt;

/// Segmento válido de paquete Java / Maven: empieza por letra o '_', luego alfanumérico y '_'.
fn is_ident_segment(segment: &str) -> bool {
    let mut chars = segment.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Raíces de paquete reservadas por el JDK (no se permiten como paquete del plugin).
const RESERVED_PACKAGE_ROOTS: &[&str] = &[
    "java", "javax", "sun", "jdk", "com.sun", "org.w3c", "org.xml",
];

/// Nombres de SDK de plataforma que no deben usarse como nombre de plugin/directorio.
const RESERVED_BASENAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Código de error de validación de identificador. Estable entre versiones: el
/// configurador (JSX) hace `match` sobre él sin parsear mensajes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentError {
    Empty,
    TooLong { max: usize },
    InvalidChars,
    TooFewSegments,
    Reserved,
}

impl fmt::Display for IdentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdentError::Empty => write!(f, "el valor no puede estar vacío"),
            IdentError::TooLong { max } => write!(f, "longitud máxima {max} caracteres"),
            IdentError::InvalidChars => write!(f, "contiene caracteres no permitidos"),
            IdentError::TooFewSegments => {
                write!(f, "se requiere al menos un punto separando segmentos")
            }
            IdentError::Reserved => write!(f, "valor reservado por la plataforma"),
        }
    }
}

impl std::error::Error for IdentError {}

/// Grupo Maven (`group`), p. ej. `dev.vibemc.example`.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct MavenGroupId(String);

impl MavenGroupId {
    pub fn parse(value: impl Into<String>) -> Result<Self, IdentError> {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(IdentError::Empty);
        }
        if trimmed.len() > 128 {
            return Err(IdentError::TooLong { max: 128 });
        }
        if !trimmed
            .split('.')
            .all(|s| !s.is_empty() && is_ident_segment(s) && !s.starts_with('-'))
        {
            return Err(IdentError::InvalidChars);
        }
        Ok(Self(trimmed.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for MavenGroupId {
    type Error = IdentError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl fmt::Display for MavenGroupId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Artefacto Maven (`artifact`), p. ej. `sky-wars-plugin`.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct ArtifactId(String);

impl ArtifactId {
    const MAX: usize = 128;
    pub fn parse(value: impl Into<String>) -> Result<Self, IdentError> {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(IdentError::Empty);
        }
        if trimmed.len() > Self::MAX {
            return Err(IdentError::TooLong { max: Self::MAX });
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
            || trimmed.starts_with(['-', '.', '_'])
            || trimmed.contains("..")
        {
            return Err(IdentError::InvalidChars);
        }
        Ok(Self(trimmed.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ArtifactId {
    type Error = IdentError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl fmt::Display for ArtifactId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Paquete Java del proyecto (donde vivirá la clase principal).
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct JavaPackage(String);

impl JavaPackage {
    pub fn parse(value: impl Into<String>) -> Result<Self, IdentError> {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(IdentError::Empty);
        }
        let segments: Vec<&str> = trimmed.split('.').collect();
        if segments.len() < 2 {
            return Err(IdentError::TooFewSegments);
        }
        if !segments
            .iter()
            .all(|s| !s.is_empty() && is_ident_segment(s))
        {
            return Err(IdentError::InvalidChars);
        }
        let root = segments[..(segments.len().min(2))].join(".");
        if RESERVED_PACKAGE_ROOTS.contains(&root.as_str())
            || RESERVED_PACKAGE_ROOTS.contains(&segments[0])
        {
            return Err(IdentError::Reserved);
        }
        Ok(Self(trimmed.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// Ruta relativa del paquete dentro de `src/main/java`.
    pub fn as_path(&self) -> String {
        self.0.replace('.', "/")
    }
    /// Nombre de clase principal derivado (para sugerencias del configurador).
    pub fn default_main_class(&self, plugin_name: &str) -> String {
        let sanitized: String = plugin_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
            .collect::<String>()
            .split_whitespace()
            .map(|w| {
                let mut chars = w.chars();
                match chars.next() {
                    Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join("");
        if sanitized.is_empty() {
            "Main".to_owned()
        } else {
            sanitized
        }
    }
}

impl TryFrom<String> for JavaPackage {
    type Error = IdentError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl fmt::Display for JavaPackage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Nombre legible del plugin (se usa en `plugin.yml`/`paper-plugin.yml` y como
/// nombre del directorio de salida).
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String")]
pub struct PluginName(String);

impl PluginName {
    pub const MAX: usize = 64;
    pub fn parse(value: impl Into<String>) -> Result<Self, IdentError> {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(IdentError::Empty);
        }
        if trimmed.chars().count() > Self::MAX {
            return Err(IdentError::TooLong { max: Self::MAX });
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.'))
            || trimmed.starts_with([' ', '-', '.', '_'])
        {
            return Err(IdentError::InvalidChars);
        }
        let lower = trimmed.to_ascii_lowercase();
        if RESERVED_BASENAMES.contains(&lower.as_str()) {
            return Err(IdentError::Reserved);
        }
        Ok(Self(trimmed.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// Nombre de directorio seguro: minúsculas, sin espacios.
    pub fn as_dir_name(&self) -> String {
        self.0.to_ascii_lowercase().replace(' ', "-")
    }
}

impl TryFrom<String> for PluginName {
    type Error = IdentError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl fmt::Display for PluginName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Versión semántica según semver.org (usada en GAV y `plugin.yml`).
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "String")]
pub struct SemVer(String);

impl SemVer {
    pub fn parse(value: impl Into<String>) -> Result<Self, IdentError> {
        let value = value.into();
        let trimmed = value.trim().trim_start_matches('v');
        if trimmed.is_empty() {
            return Err(IdentError::Empty);
        }
        let valid = {
            let core_and_rest = trimmed.splitn(2, '+').collect::<Vec<_>>();
            let core_and_pre = core_and_rest[0].splitn(2, '-').collect::<Vec<_>>();
            let numeric_segment = |s: &str| {
                !s.is_empty()
                    && s.chars().all(|c| c.is_ascii_digit())
                    && (s.len() == 1 || !s.starts_with('0'))
            };
            let is_core_numeric = |s: &str| {
                let parts: Vec<&str> = s.split('.').collect();
                parts.len() == 3 && parts.iter().all(|p| numeric_segment(p))
            };
            let pre_ok = core_and_pre.len() < 2
                || core_and_pre[1]
                    .split('.')
                    .filter(|s| !s.is_empty())
                    .all(|id| id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
            is_core_numeric(core_and_pre[0]) && pre_ok
        };
        if !valid {
            return Err(IdentError::InvalidChars);
        }
        Ok(Self(trimmed.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for SemVer {
    type Error = IdentError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Referencia a un secreto. Las credenciales NUNCA viven en el código fuente:
/// el configurador solo guarda el nombre de la variable de entorno.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String")]
pub struct EnvVarRef(String);

impl EnvVarRef {
    pub fn parse(value: impl Into<String>) -> Result<Self, IdentError> {
        let value = value.into();
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err(IdentError::Empty);
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            || trimmed.starts_with(|c: char| c.is_ascii_digit())
        {
            return Err(IdentError::InvalidChars);
        }
        Ok(Self(trimmed.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for EnvVarRef {
    type Error = IdentError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

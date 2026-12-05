//! Modelo de dominio del proyecto a generar.
//!
//! Es la fuente única de verdad: el configurador (React) edita este objeto, el
//! motor Rust lo valida, y el generador lo convierte en archivos.

use super::identifiers::{ArtifactId, EnvVarRef, JavaPackage, MavenGroupId, PluginName, SemVer};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Plataforma servidor objetivo. Cada plataforma tiene su adaptador en el
/// registro de compatibilidad: no asumimos paridad de APIs entre forks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Paper,
    Purpur,
    Pufferfish,
    Leaf,
    Folia,
    Spigot,
}

impl Platform {
    pub fn id(&self) -> &'static str {
        match self {
            Platform::Paper => "paper",
            Platform::Purpur => "purpur",
            Platform::Pufferfish => "pufferfish",
            Platform::Leaf => "leaf",
            Platform::Folia => "folia",
            Platform::Spigot => "spigot",
        }
    }

    /// Resuelve una plataforma desde su id canónico.
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "paper" => Some(Platform::Paper),
            "purpur" => Some(Platform::Purpur),
            "pufferfish" => Some(Platform::Pufferfish),
            "leaf" => Some(Platform::Leaf),
            "folia" => Some(Platform::Folia),
            "spigot" => Some(Platform::Spigot),
            _ => None,
        }
    }
    /// Plataformas que consumen el artefacto `io.papermc.paper:paper-api`
    /// (verificado en docs/research/platforms-forks.md).
    pub fn uses_paper_api(&self) -> bool {
        matches!(
            self,
            Platform::Paper | Platform::Folia | Platform::Pufferfish | Platform::Leaf
        )
    }
    /// Folia exige código region-aware: el scheduler nunca es BukkitScheduler.
    pub fn is_regionized(&self) -> bool {
        matches!(self, Platform::Folia)
    }
}

/// Arquitectura del proyecto. Cada variante tiene su generador dedicado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Architecture {
    SingleModule,
    Monolithic,
    Modular,
    MultiModule,
    Nms,
    HybridApiNms,
    MultiModuleNms,
    MultiVersion,
}

impl Architecture {
    pub fn id(&self) -> &'static str {
        match self {
            Architecture::SingleModule => "single_module",
            Architecture::Monolithic => "monolithic",
            Architecture::Modular => "modular",
            Architecture::MultiModule => "multi_module",
            Architecture::Nms => "nms",
            Architecture::HybridApiNms => "hybrid_api_nms",
            Architecture::MultiModuleNms => "multi_module_nms",
            Architecture::MultiVersion => "multi_version",
        }
    }

    pub fn is_multi_module(&self) -> bool {
        matches!(self, Self::MultiModule | Self::MultiModuleNms)
    }

    pub fn uses_nms(&self) -> bool {
        matches!(self, Self::Nms | Self::HybridApiNms | Self::MultiModuleNms)
    }
}

/// Sistema de build elegido. Gradle Kotlin DSL es el predeterminado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildSystem {
    #[default]
    GradleKotlinDsl,
    Maven,
}

/// Conjunto de componentes activables. Cada bandera habilita la generación del
/// gestor correspondiente; nada se genera si está desactivado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Components {
    pub main_class: bool,
    pub command_system: bool,
    pub event_system: bool,
    pub listener_manager: bool,
    pub config_manager: bool,
    pub message_manager: bool,
    pub permission_manager: bool,
    pub scheduler_manager: bool,
    pub database_manager: bool,
    pub cache_manager: bool,
    pub update_checker: bool,
    pub logger: bool,
    pub metrics: bool,
    pub placeholder_system: bool,
}

impl Default for Components {
    fn default() -> Self {
        Self {
            main_class: true,
            command_system: true,
            event_system: true,
            listener_manager: true,
            config_manager: true,
            message_manager: true,
            permission_manager: false,
            scheduler_manager: false,
            database_manager: false,
            cache_manager: false,
            update_checker: false,
            logger: true,
            metrics: false,
            placeholder_system: false,
        }
    }
}

impl Components {
    /// Ids de los componentes activos, para el UI y para las plantillas.
    pub fn enabled_ids(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        let candidates: [(&'static str, bool); 14] = [
            ("main_class", self.main_class),
            ("command_system", self.command_system),
            ("event_system", self.event_system),
            ("listener_manager", self.listener_manager),
            ("config_manager", self.config_manager),
            ("message_manager", self.message_manager),
            ("permission_manager", self.permission_manager),
            ("scheduler_manager", self.scheduler_manager),
            ("database_manager", self.database_manager),
            ("cache_manager", self.cache_manager),
            ("update_checker", self.update_checker),
            ("logger", self.logger),
            ("metrics", self.metrics),
            ("placeholder_system", self.placeholder_system),
        ];
        for (id, on) in candidates {
            if on {
                out.push(id);
            }
        }
        out
    }
}

/// Utilidades automáticas: solo se generan las necesarias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Utils {
    pub player_utils: bool,
    pub location_utils: bool,
    pub item_utils: bool,
    pub inventory_utils: bool,
    pub message_utils: bool,
    pub command_utils: bool,
    pub scheduler_utils: bool,
    pub config_utils: bool,
    pub database_utils: bool,
    pub version_utils: bool,
}

impl Default for Utils {
    fn default() -> Self {
        Self {
            player_utils: true,
            location_utils: true,
            item_utils: true,
            inventory_utils: false,
            message_utils: true,
            command_utils: true,
            scheduler_utils: false,
            config_utils: true,
            database_utils: false,
            version_utils: true,
        }
    }
}

impl Utils {
    pub fn enabled_ids(&self) -> Vec<&'static str> {
        let candidates: [(&'static str, bool); 10] = [
            ("player_utils", self.player_utils),
            ("location_utils", self.location_utils),
            ("item_utils", self.item_utils),
            ("inventory_utils", self.inventory_utils),
            ("message_utils", self.message_utils),
            ("command_utils", self.command_utils),
            ("scheduler_utils", self.scheduler_utils),
            ("config_utils", self.config_utils),
            ("database_utils", self.database_utils),
            ("version_utils", self.version_utils),
        ];
        candidates
            .into_iter()
            .filter_map(|(id, on)| on.then_some(id))
            .collect()
    }
}

/// Librerías opcionales soportadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Library {
    Lombok,
    Adventure,
    MiniMessage,
    PlaceholderApi,
    Vault,
    PacketEvents,
    ProtocolLib,
    Configurate,
    HikariCp,
    Slf4j,
}

impl Library {
    pub fn id(&self) -> &'static str {
        match self {
            Library::Lombok => "lombok",
            Library::Adventure => "adventure",
            Library::MiniMessage => "minimessage",
            Library::PlaceholderApi => "placeholderapi",
            Library::Vault => "vault",
            Library::PacketEvents => "packetevents",
            Library::ProtocolLib => "protocollib",
            Library::Configurate => "configurate",
            Library::HikariCp => "hikaricp",
            Library::Slf4j => "slf4j",
        }
    }
    // Las versiones NO viven aquí: las resuelve el registro de dependencias
    // (vibemc-compat), verificado contra Maven Central. Inventar versiones en
    // el modelo es justo lo que el brief prohíbe explícitamente.
}

/// Base de datos relacional/caché del plugin generado (NO de VibeMC).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseDriver {
    None,
    Sqlite,
    Mysql,
    Postgres,
}

/// Motor de caché (Redis como caché, nunca como sustituto obligatorio de BD relacional).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CacheBackend {
    None,
    InMemory,
    Redis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DatabaseConfig {
    pub driver: DatabaseDriver,
    pub pooling: bool,
    pub cache: CacheBackend,
    /// Credenciales fuera del código fuente: solo referencias a variables de entorno.
    pub credentials_env: BTreeMap<String, EnvVarRef>,
    pub migrations: bool,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            driver: DatabaseDriver::None,
            pooling: false,
            cache: CacheBackend::None,
            credentials_env: BTreeMap::new(),
            migrations: false,
        }
    }
}

/// Opciones de compilación y empaquetado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BuildOptions {
    pub system: BuildSystem,
    pub repositories: Vec<Repository>,
    pub shading: bool,
    pub relocation: bool,
    pub output_directory: String,
    pub java_version: JavaVersion,
    pub gradle_version: Option<String>,
    pub compiler_args: Vec<String>,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            system: BuildSystem::default(),
            repositories: Vec::new(),
            shading: false,
            relocation: false,
            output_directory: "build/libs".to_owned(),
            java_version: JavaVersion::Java21,
            gradle_version: None,
            compiler_args: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Repository {
    pub name: String,
    pub url: String,
}

/// Versión de Java soportada. Las versiones futuras NO se asumen: deben
/// declararse con `acknowledged_future = true`, y el registro de compatibilidad
/// decide si el binario del servidor realmente las acepta.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JavaVersion {
    /// Java 21 (LTS).
    Java21,
    /// Java 25 (LTS).
    Java25,
    /// Versión futura declarada explícitamente por el usuario.
    Future {
        version: u8,
        acknowledged_future: bool,
    },
}

impl JavaVersion {
    pub fn major(&self) -> u8 {
        match self {
            JavaVersion::Java21 => 21,
            JavaVersion::Java25 => 25,
            JavaVersion::Future { version, .. } => *version,
        }
    }
    pub fn requires_acknowledgement(&self) -> bool {
        matches!(
            self,
            JavaVersion::Future {
                acknowledged_future: false,
                ..
            }
        )
    }
}

/// Proyecto completo a generar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    /// Versión del esquema de configuración (para migraciones futuras).
    #[serde(rename = "schema_version")]
    pub schema_version: u32,
    pub name: PluginName,
    pub description: String,
    pub version: SemVer,
    pub group: MavenGroupId,
    pub artifact: ArtifactId,
    pub package: JavaPackage,
    pub platform: Platform,
    /// Versión de Minecraft (id del registro de compatibilidad, p. ej. "1.21.11").
    pub minecraft_version: String,
    /// Versión concreta del servidor (build), informativa.
    pub platform_build: Option<String>,
    pub architecture: Architecture,
    pub components: Components,
    pub libraries: Vec<Library>,
    pub database: DatabaseConfig,
    pub utils: Utils,
    pub build: BuildOptions,
    /// Autores declarados en `plugin.yml`.
    #[serde(default)]
    pub authors: Vec<String>,
    /// Sitio web / repositorio, opcional.
    #[serde(default)]
    pub website: Option<String>,
}

impl ProjectConfig {
    /// Coordenadas GAV para Gradle/Maven.
    pub fn gav(&self) -> String {
        format!("{}:{}:{}", self.group, self.artifact, self.version)
    }
    /// Versión actual del esquema.
    pub const SCHEMA_VERSION: u32 = 1;
}

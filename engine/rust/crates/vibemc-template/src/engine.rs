//! Motor de plantillas: definición declarativa de packs y render sobre contexto.

use super::condition::eval;
use handlebars::Handlebars;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    #[error("condición inválida en {file}: {message}")]
    Condition { file: String, message: String },
    #[error("error renderizando {file}: {message}")]
    Render { file: String, message: String },
    #[error("registro vacío: el pack {pack} no tiene archivos")]
    EmptyPack { pack: String },
}

/// Un archivo de plantilla. `path` y `content` admiten sintaxis Handlebars.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TemplateFile {
    /// Ruta relativa (admite variables).
    pub path: String,
    /// Contenido (admite variables y bloques de Handlebars).
    pub content: String,
    /// Condición de generación. Vacío = siempre.
    #[serde(default)]
    pub condition: String,
    /// Permisos de ejecución (scripts).
    #[serde(default)]
    pub executable: bool,
}

/// Pack de plantillas versionado.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TemplatePack {
    pub id: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub files: Vec<TemplateFile>,
}

/// Resultado de aplicar un pack: archivos ya renderizados y filtrados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedFile {
    pub path: String,
    pub content: String,
    pub executable: bool,
}

/// Aplica un pack sobre un contexto. Los archivos cuya condición no se cumple
/// se omiten (no se generan archivos vacíos ni innecesarios).
pub fn apply_pack(pack: &TemplatePack, ctx: &Value) -> Result<Vec<RenderedFile>, TemplateError> {
    if pack.files.is_empty() {
        return Err(TemplateError::EmptyPack {
            pack: pack.id.clone(),
        });
    }
    let hb = Handlebars::new();
    let mut out = Vec::new();
    for file in &pack.files {
        if !file.condition.trim().is_empty() {
            let ok = eval(&file.condition, ctx).map_err(|message| TemplateError::Condition {
                file: file.path.clone(),
                message,
            })?;
            if !ok {
                continue;
            }
        }
        let path = hb
            .render_template(&file.path, ctx)
            .map_err(|e| TemplateError::Render {
                file: file.path.clone(),
                message: e.to_string(),
            })?;
        let content =
            hb.render_template(&file.content, ctx)
                .map_err(|e| TemplateError::Render {
                    file: path.clone(),
                    message: e.to_string(),
                })?;
        out.push(RenderedFile {
            path,
            content,
            executable: file.executable,
        });
    }
    Ok(out)
}

/// Carga un pack desde JSON (definición declarativa de plantillas).
pub fn pack_from_json(raw: &str) -> Result<TemplatePack, serde_json::Error> {
    serde_json::from_str(raw)
}

/// Utilidad para construir contexto desde cualquier serializable.
pub fn context<T: serde::Serialize>(value: &T) -> Result<Value, serde_json::Error> {
    serde_json::to_value(value)
}

/// Índice de packs disponibles (id -> pack), para registrar plantillas.
#[derive(Debug, Default, Clone)]
pub struct PackRegistry {
    packs: BTreeMap<String, TemplatePack>,
}

impl PackRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, pack: TemplatePack) {
        self.packs.insert(pack.id.clone(), pack);
    }
    pub fn get(&self, id: &str) -> Option<&TemplatePack> {
        self.packs.get(id)
    }
    pub fn ids(&self) -> Vec<&str> {
        self.packs.keys().map(String::as_str).collect()
    }
}

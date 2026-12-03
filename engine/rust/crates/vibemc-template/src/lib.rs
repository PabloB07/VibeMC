//! # vibemc-template
//! Motor de plantillas del generador VibeMC.

pub mod condition;
pub mod engine;

pub use condition::eval;
pub use engine::{
    apply_pack, context, pack_from_json, PackRegistry, RenderedFile, TemplateError, TemplateFile,
    TemplatePack,
};

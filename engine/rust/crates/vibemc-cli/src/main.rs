//! # vibemc-cli
//! Interfaz de línea de comandos del motor local (usada por CI, tests y por
//! el proceso principal de Electron vía IPC).

mod build;
mod export;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use vibemc_config::ProjectConfig;
use vibemc_generator::{embedded_catalog, embedded_registry, generate, preview_compatibility};
use vibemc_template::condition::eval;

#[derive(Debug, Parser)]
#[command(name = "vibemc", version, about = "Motor generador de VibeMC", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Valida un archivo de configuración JSON sin generar nada.
    Validate { config: PathBuf },
    /// Genera el proyecto Java en un directorio.
    Generate {
        config: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Compila un proyecto Gradle o Maven generado y verifica el JAR resultante.
    Build { project: PathBuf },
    /// Empaqueta el código fuente del proyecto en un archivo ZIP.
    Export {
        project: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Lista las versiones conocidas por el registro de compatibilidad.
    Versions,
    /// Evalúa una condición de plantilla contra una configuración (utilidad).
    EvalCondition { condition: String, config: PathBuf },
}

fn load_config(path: &PathBuf) -> Result<ProjectConfig, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{path:?}: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("config inválida: {e}"))
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Validate { config } => {
            let config = match load_config(&config) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(2);
                }
            };
            let report = preview_compatibility(&config, &embedded_registry());
            for (severity, finding) in &report.findings {
                println!(
                    "{severity} {} {}: {}",
                    finding.code, finding.field, finding.message
                );
            }
            if report.is_ok() {
                println!("OK");
            } else {
                std::process::exit(1);
            }
        }
        Command::Generate { config, out } => {
            let config = match load_config(&config) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(2);
                }
            };
            let registry = embedded_registry();
            let catalog = embedded_catalog();
            match generate(&config, &registry, &catalog, &out) {
                Ok(report) => {
                    println!("generado en {}", out.display());
                    for file in &report.files {
                        println!("  {} bytes={}", file.path, file.bytes);
                    }
                    println!("archivos: {}", report.files.len());
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Command::Build { project } => match build::build_project(&project) {
            Ok(report) => {
                print!("{}", report.logs);
                println!("build completado en {:.1}s", report.duration.as_secs_f64());
                println!("JAR verificado: {}", report.jar.display());
            }
            Err(error) => {
                eprintln!("error: {error}");
                std::process::exit(1);
            }
        },
        Command::Export { project, out } => match export::export_project(&project, &out) {
            Ok(report) => {
                println!(
                    "exportado {} archivos a {}",
                    report.files,
                    report.archive.display()
                );
            }
            Err(error) => {
                eprintln!("error: {error}");
                std::process::exit(1);
            }
        },
        Command::Versions => {
            let registry = embedded_registry();
            for id in ["paper", "folia", "purpur", "leaf", "pufferfish", "spigot"] {
                let platform = vibemc_config::Platform::from_id(id).expect("plataforma");
                let supported = registry.supported_versions(platform);
                let total = registry.known_versions(platform).len();
                println!("{id}: soportadas={supported:?} ({total} releases en total)");
            }
        }
        Command::EvalCondition { condition, config } => {
            let config = match load_config(&config) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(2);
                }
            };
            let registry = embedded_registry();
            let catalog = embedded_catalog();
            let ctx = match vibemc_generator::ProjectContext::build(&config, &registry, &catalog) {
                Ok(c) => serde_json::to_value(c).unwrap(),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            };
            match eval(&condition, &ctx) {
                Ok(value) => println!("{value}"),
                Err(e) => {
                    eprintln!("condición inválida: {e}");
                    std::process::exit(2);
                }
            }
        }
    }
}

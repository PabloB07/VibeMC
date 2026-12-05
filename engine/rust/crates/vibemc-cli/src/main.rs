//! # vibemc-cli
//! Interfaz de línea de comandos del motor local (usada por CI, tests y por
//! el proceso principal de Electron vía IPC).

mod build;
mod export;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use vibemc_config::{ProjectConfig, Report};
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

fn format_validation_report(report: &Report) -> String {
    let errors: Vec<_> = report.errors().collect();
    let warnings: Vec<_> = report.warnings().collect();
    let status = if !errors.is_empty() {
        "BLOQUEADO"
    } else if !warnings.is_empty() {
        "APROBADO CON ADVERTENCIAS"
    } else {
        "APROBADO"
    };
    let error_label = if errors.len() == 1 {
        "error"
    } else {
        "errores"
    };
    let warning_label = if warnings.len() == 1 {
        "advertencia"
    } else {
        "advertencias"
    };
    let mut output = format!(
        "VERIFICACIÓN DEL PROYECTO\nEstado: {status}\nResumen: {} {error_label}, {} {warning_label}\n",
        errors.len(),
        warnings.len()
    );

    for (heading, findings) in [("ERRORES", &errors), ("ADVERTENCIAS", &warnings)] {
        if findings.is_empty() {
            continue;
        }
        output.push_str(&format!("\n{heading} ({})\n", findings.len()));
        for finding in findings {
            output.push_str(&format!(
                "- [{}] {}\n  {}\n",
                finding.code, finding.field, finding.message
            ));
        }
    }

    if errors.is_empty() && warnings.is_empty() {
        output.push_str("\nSin errores ni advertencias.\n");
    }
    output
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
            print!("{}", format_validation_report(&report));
            if !report.is_ok() {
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

#[cfg(test)]
mod tests {
    use super::format_validation_report;
    use vibemc_config::{Finding, Report, Severity};

    #[test]
    fn validation_report_groups_findings_and_shows_status_and_counts() {
        let report = Report {
            findings: vec![
                (
                    Severity::Warning,
                    Finding {
                        code: "java_minimum_inferred".into(),
                        field: "java_version".into(),
                        message: "El mínimo de Java fue inferido.".into(),
                    },
                ),
                (
                    Severity::Error,
                    Finding {
                        code: "unsupported_version".into(),
                        field: "minecraft_version".into(),
                        message: "La versión no está soportada.".into(),
                    },
                ),
            ],
        };

        let output = format_validation_report(&report);
        assert!(output.contains("Estado: BLOQUEADO"));
        assert!(output.contains("Resumen: 1 error, 1 advertencia"));
        assert!(output.find("ERRORES (1)").unwrap() < output.find("ADVERTENCIAS (1)").unwrap());
        assert!(output.contains("- [unsupported_version] minecraft_version"));
        assert!(output.contains("- [java_minimum_inferred] java_version"));
    }

    #[test]
    fn validation_report_marks_clean_projects_as_approved() {
        let output = format_validation_report(&Report::default());
        assert!(output.contains("Estado: APROBADO"));
        assert!(output.contains("Resumen: 0 errores, 0 advertencias"));
        assert!(output.contains("Sin errores ni advertencias."));
    }

    #[test]
    fn validation_report_approves_projects_with_warnings() {
        let report = Report {
            findings: vec![(
                Severity::Warning,
                Finding {
                    code: "java_minimum_inferred".into(),
                    field: "java_version".into(),
                    message: "El mínimo de Java fue inferido.".into(),
                },
            )],
        };

        let output = format_validation_report(&report);
        assert!(output.contains("Estado: APROBADO CON ADVERTENCIAS"));
        assert!(output.contains("Resumen: 0 errores, 1 advertencia"));
        assert!(report.is_ok());
    }
}

//! Validación de compatibilidad de un `ProjectConfig` contra el registro.

use super::registry::{CompatibilityRegistry, SupportStatus};
use vibemc_config::{Finding, ProjectConfig, Report, Severity};

/// Comprueba un proyecto contra el registro. Errores = el proyecto no debe
/// generarse; warnings = se puede generar pero la UI debe avisar.
pub fn check_compatibility(config: &ProjectConfig, registry: &CompatibilityRegistry) -> Report {
    let mut report = Report::default();

    // 1. la plataforma existe en el registro
    let Some(entry) = registry.platform(config.platform) else {
        report.findings.push((
            Severity::Error,
            Finding {
                code: "platform_not_registered".to_owned(),
                field: "platform".to_owned(),
                message: format!(
                    "la plataforma {} no está en el registro de compatibilidad",
                    config.platform.id()
                ),
            },
        ));
        return report;
    };

    // 2. la versión de Minecraft existe para esa plataforma
    let Some(release) = registry.find_release(config.platform, &config.minecraft_version) else {
        let supported = registry.supported_versions(config.platform);
        report.findings.push((
            Severity::Error,
            Finding {
                code: "minecraft_version_unknown".to_owned(),
                field: "minecraft_version".to_owned(),
                message: format!(
                    "{} no aparece en el registro para {} (versiones soportadas: {})",
                    config.minecraft_version,
                    config.platform.id(),
                    supported.join(", ")
                ),
            },
        ));
        return report;
    };

    // 3. Java mínimo verificado o inferido desde el requisito de Minecraft
    let java_minimum = release.java_minimum.or(release.java_minimum_inferred);
    match java_minimum {
        None => report.findings.push((
            Severity::Error,
            Finding {
                code: "java_minimum_unverified".to_owned(),
                field: "minecraft_version".to_owned(),
                message: format!(
                    "no hay fuente oficial que confirme el Java mínimo para {} {}; no se genera para no asumir compatibilidad",
                    config.platform.id(),
                    config.minecraft_version
                ),
            },
        )),
        Some(min) => {
            if release.java_minimum.is_none() {
                let basis = release
                    .java_inference_basis
                    .as_deref()
                    .unwrap_or("fuente upstream de la misma versión Minecraft");
                report.findings.push((
                    Severity::Warning,
                    Finding {
                        code: "java_minimum_inferred".to_owned(),
                        field: "minecraft_version".to_owned(),
                        message: format!(
                            "el mínimo Java {} para {} {} se infiere desde {}; la plataforma no publica ese dato",
                            min,
                            config.platform.id(),
                            config.minecraft_version,
                            basis
                        ),
                    },
                ));
            }
            if config.build.java_version.major() < min {
                report.findings.push((
                    Severity::Error,
                    Finding {
                        code: "java_version_below_minimum".to_owned(),
                        field: "build.java_version".to_owned(),
                        message: format!(
                            "Java {} es inferior al mínimo verificado (Java {}) para {} {}",
                            config.build.java_version.major(),
                            min,
                            config.platform.id(),
                            config.minecraft_version
                        ),
                    },
                ));
            }
        }
    }

    // 4. estado de soporte de la release
    match release.support_status {
        SupportStatus::Supported => {}
        SupportStatus::Unsupported => {
            let end = release
                .support_end
                .clone()
                .unwrap_or_else(|| "fecha desconocida".to_owned());
            report.findings.push((
                Severity::Warning,
                Finding {
                    code: "minecraft_version_eol".to_owned(),
                    field: "minecraft_version".to_owned(),
                    message: format!(
                        "{} {} no tiene soporte oficial (fin: {})",
                        config.platform.id(),
                        config.minecraft_version,
                        end
                    ),
                },
            ));
        }
        SupportStatus::Unknown => report.findings.push((
            Severity::Warning,
            Finding {
                code: "support_status_unknown".to_owned(),
                field: "minecraft_version".to_owned(),
                message: format!(
                    "el estado de soporte de {} {} no está verificado",
                    config.platform.id(),
                    config.minecraft_version
                ),
            },
        )),
    }

    // 5. artefacto de API resoluble
    if let Some(artifact) = &release.api_artifact {
        if !artifact.is_fully_verified() {
            report.findings.push((
                Severity::Error,
                Finding {
                    code: "api_artifact_unresolved".to_owned(),
                    field: "minecraft_version".to_owned(),
                    message: format!(
                        "la coordenada Maven de la API no está verificada ({}); no se puede generar una dependencia inventada",
                        artifact.gav()
                    ),
                },
            ));
        }
    } else {
        report.findings.push((
            Severity::Error,
            Finding {
                code: "api_artifact_missing".to_owned(),
                field: "minecraft_version".to_owned(),
                message: "el registro no tiene artefacto de API para esta versión".to_owned(),
            },
        ));
    }

    // 6. NMS solo si el registro lo permite
    if config.architecture.uses_nms() {
        let nms_available = release
            .nms_dev_bundle
            .as_ref()
            .and_then(|v| v.get("available"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !nms_available {
            report.findings.push((
                Severity::Error,
                Finding {
                    code: "nms_not_available".to_owned(),
                    field: "architecture".to_owned(),
                    message: format!(
                        "no hay dev bundle NMS verificado para {} {}; no se genera código NMS",
                        config.platform.id(),
                        config.minecraft_version
                    ),
                },
            ));
        }
    }

    // 7. Folia: código region-aware
    if entry.regionized_threading {
        if !config.components.scheduler_manager && !config.utils.scheduler_utils {
            report.findings.push((
                Severity::Error,
                Finding {
                    code: "folia_requires_region_scheduler".to_owned(),
                    field: "components.scheduler_manager".to_owned(),
                    message: "Folia exige scheduler region-aware: activa el gestor de scheduler (o SchedulerUtils)".to_owned(),
                },
            ));
        }
        if !config.components.scheduler_manager && config.utils.scheduler_utils {
            report.findings.push((
                Severity::Warning,
                Finding {
                    code: "folia_scheduler_utils_only".to_owned(),
                    field: "components.scheduler_manager".to_owned(),
                    message: "SchedulerUtils está activo pero sin gestor de scheduler; revisa las rutas region-aware".to_owned(),
                },
            ));
        }
    }

    // 8. coherencia de plataforma declarada en el modelo vs registro
    if entry.uses_paper_api != config.platform.uses_paper_api() {
        report.findings.push((
            Severity::Warning,
            Finding {
                code: "paper_api_mismatch".to_owned(),
                field: "platform".to_owned(),
                message: format!(
                    "el registro dice uses_paper_api={} para {}, el modelo dice {}; revisar",
                    entry.uses_paper_api,
                    config.platform.id(),
                    config.platform.uses_paper_api()
                ),
            },
        ));
    }

    report
}

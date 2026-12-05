use vibemc_compat::*;
use vibemc_config::*;

fn registry() -> CompatibilityRegistry {
    embedded_registry().expect("registry embebido válido")
}

fn paper_config() -> ProjectConfig {
    ProjectConfig {
        schema_version: CONFIG_SCHEMA_VERSION,
        name: PluginName::parse("Compat Test").unwrap(),
        description: "test".to_owned(),
        version: SemVer::parse("1.0.0").unwrap(),
        group: MavenGroupId::parse("dev.vibemc").unwrap(),
        artifact: ArtifactId::parse("compat-test").unwrap(),
        package: JavaPackage::parse("dev.vibemc.compattest").unwrap(),
        platform: Platform::Paper,
        minecraft_version: "1.21.11".to_owned(),
        platform_build: None,
        architecture: Architecture::SingleModule,
        components: Components::default(),
        libraries: Vec::new(),
        database: DatabaseConfig::default(),
        utils: Utils::default(),
        build: BuildOptions::default(),
        authors: vec![],
        website: None,
    }
}

#[test]
fn embedded_registry_loads_and_validates() {
    let registry = registry();
    assert_eq!(registry.schema_version, 1);
    assert!(
        registry.sources.len() >= 4,
        "debe declarar sus fuentes oficiales"
    );
    for source in &registry.sources {
        assert!(
            source.url.starts_with("https://"),
            "fuente no https: {}",
            source.url
        );
        assert_eq!(source.kind, "official", "fuente no oficial: {}", source.id);
    }
}

#[test]
fn paper_26_3_needs_java_25_and_1_21_11_needs_java_21() {
    let registry = registry();
    let latest = registry
        .find_release(Platform::Paper, "26.3")
        .expect("26.3 presente");
    assert_eq!(latest.java_minimum, Some(25));
    assert_eq!(latest.support_status, SupportStatus::Supported);
    assert_eq!(
        latest.api_artifact.as_ref().and_then(|a| a.version.clone()),
        Some("26.3.build.273-stable".to_owned()),
        "coordenada verificada desde repo.papermc.io"
    );
    let l = registry.find_release(Platform::Paper, "1.21.11").unwrap();
    assert_eq!(l.java_minimum, Some(21));
}

#[test]
fn forks_keep_official_and_inferred_java_minima_separate() {
    let registry = registry();
    let spigot = registry
        .find_release(Platform::Spigot, "1.21.11")
        .expect("spigot 1.21.11");
    assert_eq!(spigot.java_minimum, None);
    assert_eq!(spigot.java_minimum_inferred, Some(21));
    let purpur = registry
        .find_release(Platform::Purpur, "26.3")
        .expect("purpur 26.3");
    assert_eq!(purpur.java_minimum, None);
    assert_eq!(purpur.java_minimum_inferred, Some(25));
    let leaf = registry
        .find_release(Platform::Leaf, "26.3")
        .expect("leaf 26.3");
    assert_eq!(leaf.java_minimum, None);
    assert_eq!(leaf.java_minimum_inferred, Some(25));
}

#[test]
fn forks_use_inferred_minimum_with_warning_and_still_enforce_java_level() {
    let registry = registry();
    for platform in [Platform::Purpur, Platform::Leaf, Platform::Spigot] {
        let mut config = paper_config();
        config.platform = platform;
        config.minecraft_version = "1.21.11".to_owned();
        let report = check_compatibility(&config, &registry);
        assert!(report.is_ok(), "{platform:?}: {:?}", report.findings);
        assert!(report
            .warnings()
            .any(|finding| finding.code == "java_minimum_inferred"));

        config.minecraft_version = "26.3".to_owned();
        config.build.java_version = JavaVersion::Java21;
        let report = check_compatibility(&config, &registry);
        assert!(report
            .errors()
            .any(|finding| finding.code == "java_version_below_minimum"));
    }
}

#[test]
fn platform_without_even_an_inferred_minimum_remains_blocked() {
    let registry = registry();
    let mut config = paper_config();
    config.platform = Platform::Spigot;
    config.minecraft_version = "1.8".to_owned();
    let report = check_compatibility(&config, &registry);
    assert!(report
        .errors()
        .any(|finding| finding.code == "java_minimum_unverified"));
}

#[test]
fn java_below_minimum_is_an_error() {
    let registry = registry();
    let mut config = paper_config();
    config.minecraft_version = "26.3".to_owned();
    config.build.java_version = JavaVersion::Java21;
    let report = check_compatibility(&config, &registry);
    assert!(
        report
            .errors()
            .any(|f| f.code == "java_version_below_minimum"),
        "Java 21 en MC 26.3 (mínimo 25) debe fallar"
    );
    config.build.java_version = JavaVersion::Java25;
    assert!(check_compatibility(&config, &registry).is_ok());
}

#[test]
fn eol_version_warns_but_generates() {
    let registry = registry();
    let mut config = paper_config();
    config.minecraft_version = "1.20.6".to_owned();
    config.build.java_version = JavaVersion::Java25;
    let report = check_compatibility(&config, &registry);
    assert!(report.is_ok(), "no debe haber errores");
    assert!(report.warnings().any(|f| f.code == "minecraft_version_eol"));
}

#[test]
fn unknown_minecraft_version_is_an_error() {
    let registry = registry();
    let mut config = paper_config();
    config.minecraft_version = "1.99.99".to_owned();
    let report = check_compatibility(&config, &registry);
    assert!(report
        .errors()
        .any(|f| f.code == "minecraft_version_unknown"));
}

#[test]
fn folia_requires_region_scheduler() {
    let registry = registry();
    let mut config = paper_config();
    config.platform = Platform::Folia;
    config.minecraft_version = "26.3".to_owned();
    config.build.java_version = JavaVersion::Java25;
    let report = check_compatibility(&config, &registry);
    assert!(
        report
            .errors()
            .any(|f| f.code == "folia_requires_region_scheduler"),
        "{:?}",
        report.findings
    );
    config.components.scheduler_manager = true;
    assert!(
        check_compatibility(&config, &registry).is_ok(),
        "con scheduler region-aware Folia debe pasar"
    );
}

#[test]
fn nms_on_paper_is_available_only_when_registry_says_so() {
    let registry = registry();
    let mut config = paper_config();
    config.architecture = Architecture::Nms;
    assert!(
        check_compatibility(&config, &registry).is_ok(),
        "paper 1.21.11 tiene dev bundle registrado"
    );

    config.minecraft_version = "1.21.4".to_owned();
    config.build.java_version = JavaVersion::Java25;
    let report = check_compatibility(&config, &registry);
    assert!(
        report.errors().all(|f| f.code != "nms_not_available"),
        "el dev bundle también debe estar disponible en 1.21.4: {:?}",
        report.findings
    );
}

#[test]
fn multi_module_nms_requires_a_verified_bundle_for_the_selected_release() {
    let registry = registry();
    let mut config = paper_config();
    config.architecture = Architecture::MultiModuleNms;
    assert!(check_compatibility(&config, &registry).is_ok());

    config.platform = Platform::Purpur;
    config.minecraft_version = "1.21.11".to_owned();
    let report = check_compatibility(&config, &registry);
    assert!(report
        .errors()
        .any(|finding| finding.code == "nms_not_available"));
}

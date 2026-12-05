use vibemc_config::*;

fn base_config() -> ProjectConfig {
    ProjectConfig {
        schema_version: CONFIG_SCHEMA_VERSION,
        name: PluginName::parse("Sky Wars").unwrap(),
        description: "Plugin de ejemplo".to_owned(),
        version: SemVer::parse("1.0.0").unwrap(),
        group: MavenGroupId::parse("dev.vibemc").unwrap(),
        artifact: ArtifactId::parse("sky-wars").unwrap(),
        package: JavaPackage::parse("dev.vibemc.skywars").unwrap(),
        platform: Platform::Paper,
        minecraft_version: "1.21.11".to_owned(),
        platform_build: None,
        architecture: Architecture::SingleModule,
        components: Components::default(),
        libraries: Vec::new(),
        database: DatabaseConfig::default(),
        utils: Utils::default(),
        build: BuildOptions::default(),
        authors: vec!["VibeMC".to_owned()],
        website: None,
    }
}

#[test]
fn identifiers_accept_valid_values() {
    assert!(MavenGroupId::parse("dev.vibemc.example").is_ok());
    assert!(MavenGroupId::parse("com.a").is_ok());
    assert!(
        MavenGroupId::parse("single").is_ok(),
        "Maven permite groupId de un segmento"
    );
    assert!(ArtifactId::parse("paper-api").is_ok());
    assert!(ArtifactId::parse("HikariCP").is_ok());
    assert!(JavaPackage::parse("dev.vibemc.core").is_ok());
    assert!(PluginName::parse("Sky_Wars-2").is_ok());
    assert!(SemVer::parse("1.0.0-alpha.1+build.5").is_ok());
    assert!(SemVer::parse("1.2.3-rc.1").is_ok(), "prerelease válida");
    assert!(
        SemVer::parse("1.2.3+build.5").is_ok(),
        "build metadata válida"
    );
    assert!(SemVer::parse("v1.2.3").is_ok(), "se tolera el prefijo v");
    assert!(EnvVarRef::parse("DB_PASSWORD").is_ok());
}

#[test]
fn semver_rejects_malformed_versions() {
    for bad in [
        "1.2",     // falta patch
        "1.2.3.4", // cuarto segmento
        "01.2.3",  // cero a la izquierda
        "1.2.x",   // no numérico
        "1..3",    // segmento vacío
    ] {
        assert!(SemVer::parse(bad).is_err(), "{bad} no es semver");
    }
}

#[test]
fn identifiers_reject_invalid_values() {
    assert!(MavenGroupId::parse("dev..vibemc").is_err());
    assert!(MavenGroupId::parse("-dev").is_err());
    assert!(ArtifactId::parse("..libs").is_err());
    assert!(ArtifactId::parse("bad artifact").is_err());
    assert!(
        JavaPackage::parse("java.plugin").is_err(),
        "paquete reservado JDK"
    );
    assert!(
        JavaPackage::parse("javax.plugin").is_err(),
        "paquete reservado JDK"
    );
    assert!(JavaPackage::parse("con").is_err(), "mínimo dos segmentos");
    assert!(PluginName::parse(".hidden").is_err());
    assert!(
        PluginName::parse("CON").is_err(),
        "nombre reservado de Windows"
    );
}

#[test]
fn java_package_reserved_segments() {
    for pkg in [
        "java.util",
        "javax.mail",
        "sun.misc",
        "jdk.internal",
        "com.sun.tools",
    ] {
        let err = JavaPackage::parse(pkg).unwrap_err();
        assert_eq!(
            err,
            IdentError::Reserved,
            "{pkg} debe ser reservado, obtuvo {err:?}"
        );
    }
}

#[test]
fn base_config_is_valid() {
    let report = validate_config(&base_config());
    assert!(report.is_ok(), "hallazgos: {:?}", report.findings);
}

#[test]
fn java_version_rules() {
    let mut config = base_config();
    config.build.java_version = JavaVersion::Java25;
    assert!(validate_config(&config).is_ok());

    config.build.java_version = JavaVersion::Future {
        version: 26,
        acknowledged_future: false,
    };
    let report = validate_config(&config);
    assert!(report
        .errors()
        .any(|f| f.code == "java_future_unacknowledged"));
    assert!(report
        .warnings()
        .any(|f| f.code == "java_newer_than_latest_lts"));

    config.build.java_version = JavaVersion::Future {
        version: 26,
        acknowledged_future: true,
    };
    assert!(validate_config(&config).is_ok());
}

#[test]
fn database_requires_manager() {
    let mut config = base_config();
    config.database.driver = DatabaseDriver::Sqlite;
    let report = validate_config(&config);
    assert!(report
        .errors()
        .any(|f| f.code == "database_without_manager"));

    config.components.database_manager = true;
    assert!(validate_config(&config).is_ok());
}

#[test]
fn duplicate_libraries_are_rejected() {
    let mut config = base_config();
    config.libraries = vec![Library::Lombok, Library::Lombok];
    let report = validate_config(&config);
    assert!(report.errors().any(|f| f.code == "library_duplicate"));
}

#[test]
fn repositories_must_be_https() {
    let mut config = base_config();
    config.build.repositories = vec![Repository {
        name: "insecure".to_owned(),
        url: "http://maven.example.com".to_owned(),
    }];
    let report = validate_config(&config);
    assert!(report.errors().any(|f| f.code == "repository_not_https"));
}

#[test]
fn nms_architectures_require_gradle() {
    let mut config = base_config();
    config.architecture = Architecture::Nms;
    config.build.system = BuildSystem::Maven;

    let report = validate_config(&config);
    assert!(report
        .errors()
        .any(|finding| finding.code == "nms_requires_gradle"));

    config.architecture = Architecture::MultiModuleNms;
    config.build.system = BuildSystem::GradleKotlinDsl;
    assert!(validate_config(&config).is_ok());
}

#[test]
fn json_roundtrip_rejects_unknown_fields() {
    let mut json = serde_json::to_value(base_config()).unwrap();
    json.as_object_mut()
        .unwrap()
        .insert("typo_field".to_owned(), serde_json::json!("x"));
    let err = serde_json::from_value::<ProjectConfig>(json)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("typo_field"),
        "unknown fields must be denied: {err}"
    );
}

#[test]
fn json_roundtrip_ok() {
    let config = base_config();
    let json = to_json_pretty(&config).unwrap();
    assert_eq!(from_json_str(&json).unwrap(), config);
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["platform"], "paper");
    assert_eq!(value["architecture"], "single_module");
    assert_eq!(value["build"]["java_version"]["kind"], "java21");
}

#[test]
fn derived_names() {
    assert_eq!(
        JavaPackage::parse("dev.vibemc.skywars")
            .unwrap()
            .default_main_class("Sky Wars"),
        "SkyWars"
    );
    assert_eq!(
        PluginName::parse("Sky Wars").unwrap().as_dir_name(),
        "sky-wars"
    );
}

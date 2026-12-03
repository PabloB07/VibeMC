use tempfile::TempDir;
use vibemc_config::*;
use vibemc_generator::*;

fn config() -> ProjectConfig {
    ProjectConfig {
        schema_version: CONFIG_SCHEMA_VERSION,
        name: PluginName::parse("Sky Wars").unwrap(),
        description: "Minijuego de sky wars".to_owned(),
        version: SemVer::parse("1.4.2").unwrap(),
        group: MavenGroupId::parse("dev.vibemc.example").unwrap(),
        artifact: ArtifactId::parse("sky-wars").unwrap(),
        package: JavaPackage::parse("dev.vibemc.example.skywars".to_owned()).unwrap(),
        platform: Platform::Paper,
        minecraft_version: "1.21.11".to_owned(),
        platform_build: None,
        architecture: Architecture::SingleModule,
        components: Components {
            command_system: true,
            message_manager: true,
            scheduler_manager: false,
            database_manager: false,
            cache_manager: false,
            logger: true,
            update_checker: true,
            metrics: false,
            ..Components::default()
        },
        libraries: vec![Library::MiniMessage, Library::Adventure],
        database: DatabaseConfig::default(),
        utils: Utils::default(),
        build: BuildOptions::default(),
        authors: vec!["VibeMC".to_owned()],
        website: None,
    }
}

#[test]
fn generates_a_complete_paper_project() {
    let dir = TempDir::new().unwrap();
    let registry = embedded_registry();
    let catalog = embedded_catalog();
    let report = generate(&config(), &registry, &catalog, dir.path()).unwrap();

    let paths: Vec<&str> = report.files.iter().map(|f| f.path.as_str()).collect();
    for expected in [
        "settings.gradle.kts",
        "build.gradle.kts",
        "gradle.properties",
        "gradlew",
        ".gitignore",
        "src/main/java/dev/vibemc/example/skywars/SkyWarsPlugin.java",
        "src/main/java/dev/vibemc/example/skywars/MessageManager.java",
        "src/main/java/dev/vibemc/example/skywars/CommandManager.java",
        "src/main/java/dev/vibemc/example/skywars/PluginLogger.java",
        "src/main/java/dev/vibemc/example/skywars/UpdateChecker.java",
        "src/main/java/dev/vibemc/example/skywars/util/VersionUtils.java",
        "src/main/java/dev/vibemc/example/skywars/util/CommandUtils.java",
        "src/test/java/dev/vibemc/example/skywars/util/VersionUtilsTest.java",
        "src/main/resources/paper-plugin.yml",
        "src/main/resources/config.yml",
        "src/main/resources/messages.yml",
        "src/test/java/dev/vibemc/example/skywars/ProjectSanityTest.java",
        "README.md",
        "docs/GUIA-DE-USO.md",
        "scripts/build.sh",
    ] {
        assert!(
            paths.contains(&expected),
            " falta {expected}; generados: {paths:?}"
        );
    }

    // lo no pedido NO se genera
    for not_expected in [
        "src/main/java/dev/vibemc/example/skywars/SchedulerManager.java",
        "src/main/java/dev/vibemc/example/skywars/DatabaseManager.java",
        "src/main/java/dev/vibemc/example/skywars/FoliaScheduler.java",
        "src/main/java/dev/vibemc/example/skywars/MetricsReporter.java",
        "src/main/java/dev/vibemc/example/skywars/util/DatabaseUtils.java",
        "src/main/resources/plugin.yml",
        "pom.xml",
    ] {
        assert!(
            !paths.contains(&not_expected),
            "no debía generarse {not_expected}"
        );
    }

    // El build file usa la coordenada verificada y el Java correcto
    let build = std::fs::read_to_string(dir.path().join("build.gradle.kts")).unwrap();
    let settings = std::fs::read_to_string(dir.path().join("settings.gradle.kts")).unwrap();
    assert!(
        settings.contains("RepositoriesMode.FAIL_ON_PROJECT_REPOS"),
        "{settings}"
    );
    assert!(
        settings.contains(
            "id(\"org.gradle.toolchains.foojay-resolver-convention\") version \"1.0.0\""
        ),
        "{settings}"
    );
    assert!(
        build.contains("io.papermc.paper:paper-api:1.21.11-R0.1-SNAPSHOT"),
        "{build}"
    );
    assert!(build.contains("JavaLanguageVersion.of(21)"), "{build}");
    assert!(
        build.contains("net.kyori:adventure-text-minimessage"),
        "{build}"
    );
    assert!(
        !build.contains("paperweight"),
        "sin NMS no debe pedir paperweight"
    );
    assert!(
        !build.contains("shadow"),
        "sin shading no debe pedir shadow"
    );

    // Descriptor correcto para Paper
    let descriptor =
        std::fs::read_to_string(dir.path().join("src/main/resources/paper-plugin.yml")).unwrap();
    assert!(
        descriptor.contains("main: dev.vibemc.example.skywars.SkyWarsPlugin"),
        "{descriptor}"
    );
    assert!(descriptor.contains("api-version: '1.21.11'"));
    assert!(descriptor.contains("authors: ['VibeMC']"));

    // La clase principal compila semánticamente (paquete + nombre)
    let main = std::fs::read_to_string(
        dir.path()
            .join("src/main/java/dev/vibemc/example/skywars/SkyWarsPlugin.java"),
    )
    .unwrap();
    assert!(main.contains("package dev.vibemc.example.skywars;"));
    assert!(main.contains("public final class SkyWarsPlugin extends JavaPlugin"));
    for file in report
        .files
        .iter()
        .filter(|file| file.path.ends_with(".java"))
    {
        let source = std::fs::read_to_string(dir.path().join(&file.path)).unwrap();
        assert!(
            !source.contains("PluginPlugin") && !source.contains("{{main_class}}"),
            "{} contiene referencias Java sin resolver",
            file.path
        );
    }
}

#[test]
fn folia_generates_region_scheduler_not_bukkit() {
    let dir = TempDir::new().unwrap();
    let mut c = config();
    c.platform = Platform::Folia;
    c.minecraft_version = "26.3".to_owned();
    c.build.java_version = JavaVersion::Java25;
    c.components.scheduler_manager = true;

    let report = generate(&c, &embedded_registry(), &embedded_catalog(), dir.path()).unwrap();
    let paths: Vec<&str> = report.files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"src/main/java/dev/vibemc/example/skywars/FoliaScheduler.java"));

    let scheduler = std::fs::read_to_string(
        dir.path()
            .join("src/main/java/dev/vibemc/example/skywars/SchedulerManager.java"),
    )
    .unwrap();
    assert!(
        scheduler.contains("getGlobalRegionScheduler") && scheduler.contains("RegionScheduler"),
        "el scheduler de Folia debe ser region-aware"
    );
}

#[test]
fn maven_config_generates_pom_not_gradle() {
    let dir = TempDir::new().unwrap();
    let mut c = config();
    c.build.system = BuildSystem::Maven;
    let report = generate(&c, &embedded_registry(), &embedded_catalog(), dir.path()).unwrap();
    let paths: Vec<&str> = report.files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"pom.xml"));
    assert!(!paths.contains(&"build.gradle.kts"));
    assert!(!paths.contains(&"gradlew"));

    let pom = std::fs::read_to_string(dir.path().join("pom.xml")).unwrap();
    assert!(pom.contains("io.papermc.paper"), "{pom}");
    assert!(
        pom.contains("<maven.compiler.release>21</maven.compiler.release>"),
        "{pom}"
    );
    assert!(
        pom.contains("<artifactId>maven-surefire-plugin</artifactId>")
            && pom.contains("<version>3.6.1</version>"),
        "Maven debe ejecutar las pruebas JUnit 5: {pom}"
    );
    assert!(
        !pom.contains("<version>{{"),
        "no deben quedar variables sin renderizar: {pom}"
    );
}

#[test]
fn refuses_to_generate_for_unverified_java_minimum() {
    let dir = TempDir::new().unwrap();
    let mut c = config();
    c.platform = Platform::Spigot; // sin Java verificado en el registro
    let err = generate(&c, &embedded_registry(), &embedded_catalog(), dir.path()).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("compatibilidad"),
        "debe bloquear: {message}"
    );
    assert!(
        !dir.path().join("build.gradle.kts").exists(),
        "no debe escribir nada si la compatibilidad falla"
    );
}

#[test]
fn refuses_unverified_libraries() {
    let dir = TempDir::new().unwrap();
    let mut c = config();
    c.libraries = vec![Library::ProtocolLib];
    let err = generate(&c, &embedded_registry(), &embedded_catalog(), dir.path()).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("sin coordenada verificada"),
        "librerías no verificadas deben bloquear: {message}"
    );
    assert!(message.contains("protocollib"), "{message}");
}

#[test]
fn placeholderapi_uses_verified_coordinate_and_repository() {
    let gradle_dir = TempDir::new().unwrap();
    let mut c = config();
    c.libraries = vec![Library::PlaceholderApi];
    generate(
        &c,
        &embedded_registry(),
        &embedded_catalog(),
        gradle_dir.path(),
    )
    .unwrap();

    let settings = std::fs::read_to_string(gradle_dir.path().join("settings.gradle.kts")).unwrap();
    assert!(
        settings.contains(
            "maven(\"https://repo.helpch.at/releases\") { name = \"library-placeholderapi\" }"
        ),
        "{settings}"
    );
    assert!(!settings.contains("jitpack.io"), "{settings}");
    let build = std::fs::read_to_string(gradle_dir.path().join("build.gradle.kts")).unwrap();
    assert!(
        build.contains("compileOnly(\"me.clip:placeholderapi:2.12.3\")"),
        "{build}"
    );

    let maven_dir = TempDir::new().unwrap();
    c.build.system = BuildSystem::Maven;
    generate(
        &c,
        &embedded_registry(),
        &embedded_catalog(),
        maven_dir.path(),
    )
    .unwrap();
    let pom = std::fs::read_to_string(maven_dir.path().join("pom.xml")).unwrap();
    assert!(
        pom.contains(
            "<id>library-placeholderapi</id>\n      <url>https://repo.helpch.at/releases</url>"
        ),
        "{pom}"
    );
    assert!(
        pom.contains(
            "<groupId>me.clip</groupId>\n      <artifactId>placeholderapi</artifactId>\n      <version>2.12.3</version>\n      <scope>provided</scope>"
        ),
        "{pom}"
    );
}

#[test]
fn jitpack_repository_is_added_only_for_jitpack_libraries() {
    let dir = TempDir::new().unwrap();
    let mut c = config();
    c.libraries = vec![Library::Vault];
    generate(&c, &embedded_registry(), &embedded_catalog(), dir.path()).unwrap();

    let settings = std::fs::read_to_string(dir.path().join("settings.gradle.kts")).unwrap();
    assert!(settings.contains("maven(\"https://jitpack.io\") { name = \"jitpack\" }"));
    assert!(!settings.contains("library-vault"));
}

#[test]
fn shading_and_relocation_are_only_wired_together() {
    let dir = TempDir::new().unwrap();
    let mut c = config();
    c.build.shading = true;
    c.build.relocation = true;
    c.libraries = vec![Library::Slf4j];
    let report = generate(&c, &embedded_registry(), &embedded_catalog(), dir.path()).unwrap();
    assert!(report.files.iter().any(|f| f.path == "build.gradle.kts"));
    let build = std::fs::read_to_string(dir.path().join("build.gradle.kts")).unwrap();
    assert!(build.contains("com.gradleup.shadow"), "{build}");
    assert!(build.contains("relocate("), "{build}");
    assert!(
        build.contains("dev.vibemc.example.skywars.shaded"),
        "{build}"
    );
}

#[test]
fn path_traversal_is_blocked() {
    let root = TempDir::new().unwrap();
    // rutas normales: se resuelven dentro del root
    let ok = safe_path_under("src/main/java/A.java", root.path()).unwrap();
    assert!(ok.starts_with(root.path()));

    // rutas de escape POSIX: rechazadas antes de tocar disco
    for malicious in [
        "../escape.txt",
        "src/../../../escape.txt",
        "/etc/passwd",
        "src/main/../../../../escape.txt",
        "src/../../escape.txt",
    ] {
        assert!(
            safe_path_under(malicious, root.path()).is_err(),
            "{malicious} debe rechazarse"
        );
    }
    assert!(!std::path::Path::new("escape.txt").exists());
}

#[test]
fn catalog_and_registry_roundtrip_from_disk() {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../generator/compatibility");
    assert!(DependencyCatalog::load(repo_root.join("dependencies.json")).is_ok());
    assert!(vibemc_compat::CompatibilityRegistry::load(repo_root.join("registry.json")).is_ok());
}

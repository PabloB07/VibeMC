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
        "src/main/resources/plugin.yml",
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
        "src/main/resources/paper-plugin.yml",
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
        settings
            .contains("id(\"org.gradle.toolchains.foojay-resolver-convention\") version \"1.0.0\""),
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

    // Descriptor Bukkit compatible para Paper y Spigot, con comandos registrados.
    let descriptor =
        std::fs::read_to_string(dir.path().join("src/main/resources/plugin.yml")).unwrap();
    assert!(
        descriptor.contains("main: dev.vibemc.example.skywars.SkyWarsPlugin"),
        "{descriptor}"
    );
    assert!(descriptor.contains("api-version: 1.21.11"));
    assert!(descriptor.contains("authors: ['VibeMC']"));
    assert!(descriptor.contains("commands:\n  sky-wars:"));
    assert!(descriptor.contains("sky-wars.admin:"));

    // La clase principal compila semánticamente (paquete + nombre)
    let main = std::fs::read_to_string(
        dir.path()
            .join("src/main/java/dev/vibemc/example/skywars/SkyWarsPlugin.java"),
    )
    .unwrap();
    assert!(main.contains("package dev.vibemc.example.skywars;"));
    assert!(main.contains("public final class SkyWarsPlugin extends JavaPlugin"));
    assert!(main.contains("commandManager.bind(\"sky-wars\")"));
    assert!(main.contains("commandManager.register(\"reload\", \"sky-wars.admin\""));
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
fn command_system_is_bound_and_independent_from_message_manager() {
    let dir = TempDir::new().unwrap();
    let mut project = config();
    project.components.message_manager = false;
    generate(
        &project,
        &embedded_registry(),
        &embedded_catalog(),
        dir.path(),
    )
    .unwrap();

    let command_manager = std::fs::read_to_string(
        dir.path()
            .join("src/main/java/dev/vibemc/example/skywars/CommandManager.java"),
    )
    .unwrap();
    assert!(command_manager.contains("implements CommandExecutor, TabCompleter"));
    assert!(command_manager.contains("CommandSuggester"));
    assert!(command_manager.contains("sender.hasPermission"));
    assert!(command_manager.contains("putIfAbsent"));
    assert!(command_manager.contains("command.setTabCompleter(this)"));
    assert!(!command_manager.contains("MessageManager"));

    let main = std::fs::read_to_string(
        dir.path()
            .join("src/main/java/dev/vibemc/example/skywars/SkyWarsPlugin.java"),
    )
    .unwrap();
    assert!(main.contains("commandManager.bind(\"sky-wars\")"));
    assert!(main.contains("reloadConfig()"));

    let descriptor =
        std::fs::read_to_string(dir.path().join("src/main/resources/plugin.yml")).unwrap();
    assert!(descriptor.contains("sky-wars.admin:"));
}

#[test]
fn disabling_the_command_system_removes_command_wiring() {
    let dir = TempDir::new().unwrap();
    let mut project = config();
    project.components.command_system = false;
    let report = generate(
        &project,
        &embedded_registry(),
        &embedded_catalog(),
        dir.path(),
    )
    .unwrap();

    assert!(!report
        .files
        .iter()
        .any(|file| file.path.ends_with("/CommandManager.java")));
    let main = std::fs::read_to_string(
        dir.path()
            .join("src/main/java/dev/vibemc/example/skywars/SkyWarsPlugin.java"),
    )
    .unwrap();
    assert!(!main.contains("CommandManager"));
    let descriptor =
        std::fs::read_to_string(dir.path().join("src/main/resources/plugin.yml")).unwrap();
    assert!(!descriptor.contains("commands:"));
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
    assert!(
        scheduler.contains("runAtFixedRate")
            && scheduler.contains("runDelayed")
            && scheduler.contains("\"Folia\".equalsIgnoreCase")
            && scheduler.contains("getAsyncScheduler().runNow")
            && scheduler.contains("scheduledTask -> task.run()"),
        "las tareas repetitivas y retardadas deben usar los adaptadores de Folia"
    );

    let folia_scheduler = std::fs::read_to_string(
        dir.path()
            .join("src/main/java/dev/vibemc/example/skywars/FoliaScheduler.java"),
    )
    .unwrap();
    assert!(
        folia_scheduler.contains("run(plugin, scheduledTask -> task.run(), retired)")
            && folia_scheduler.contains("runDelayed(plugin, scheduledTask -> task.run(), delay)"),
        "las tareas de entidad y retardadas deben adaptarse a las APIs de Folia"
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
fn generates_with_warning_when_java_minimum_is_inferred() {
    let dir = TempDir::new().unwrap();
    let mut c = config();
    c.platform = Platform::Spigot; // el mínimo se infiere desde el registro de Minecraft
    let report = generate(&c, &embedded_registry(), &embedded_catalog(), dir.path()).unwrap();
    assert!(
        report
            .compatibility
            .warnings()
            .any(|finding| finding.code == "java_minimum_inferred"),
        "debe advertir que el mínimo Java de Spigot se infirió"
    );
    assert!(dir.path().join("build.gradle.kts").exists());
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
    c.components.placeholder_system = true;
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
    let placeholder_hook = std::fs::read_to_string(
        gradle_dir
            .path()
            .join("src/main/java/dev/vibemc/example/skywars/PlaceholderHook.java"),
    )
    .unwrap();
    assert!(placeholder_hook.contains("return super.register();"));
    assert!(!placeholder_hook.contains("return register();"));

    let descriptor =
        std::fs::read_to_string(gradle_dir.path().join("src/main/resources/plugin.yml")).unwrap();
    assert!(descriptor.contains("\nsoftdepend: [PlaceholderAPI]\n"));
    assert!(!descriptor.contains("softdepends:"));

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

#[test]
fn multi_module_gradle_generates_api_and_plugin_modules() {
    let dir = TempDir::new().unwrap();
    let mut project = config();
    project.architecture = Architecture::MultiModule;
    let report = generate(
        &project,
        &embedded_registry(),
        &embedded_catalog(),
        dir.path(),
    )
    .unwrap();
    let paths: Vec<&str> = report.files.iter().map(|file| file.path.as_str()).collect();

    for expected in [
        "settings.gradle.kts",
        "modules/api/build.gradle.kts",
        "modules/plugin/build.gradle.kts",
        "modules/api/src/main/java/dev/vibemc/example/skywars/SkyWarsPluginApi.java",
        "modules/plugin/src/main/java/dev/vibemc/example/skywars/SkyWarsPlugin.java",
        "modules/plugin/src/main/resources/plugin.yml",
    ] {
        assert!(paths.contains(&expected), "falta {expected}: {paths:?}");
    }
    assert!(!paths.contains(&"src/main/resources/plugin.yml"));

    let settings = std::fs::read_to_string(dir.path().join("settings.gradle.kts")).unwrap();
    assert!(settings.contains("include(\"api\", \"plugin\")"));
    let plugin_build =
        std::fs::read_to_string(dir.path().join("modules/plugin/build.gradle.kts")).unwrap();
    assert!(plugin_build.contains("implementation(project(\":api\"))"));
    assert!(
        plugin_build.contains("compileOnly(\"io.papermc.paper:paper-api:1.21.11-R0.1-SNAPSHOT\")")
    );
    assert!(plugin_build.contains("from(project(\":api\").layout.buildDirectory"));
    let main = std::fs::read_to_string(
        dir.path()
            .join("modules/plugin/src/main/java/dev/vibemc/example/skywars/SkyWarsPlugin.java"),
    )
    .unwrap();
    assert!(main.contains("implements SkyWarsPluginApi"));
    assert!(main.contains("public void reload()"));
}

#[test]
fn multi_module_maven_generates_a_reactor_that_bundles_the_api() {
    let dir = TempDir::new().unwrap();
    let mut project = config();
    project.architecture = Architecture::MultiModule;
    project.build.system = BuildSystem::Maven;
    let report = generate(
        &project,
        &embedded_registry(),
        &embedded_catalog(),
        dir.path(),
    )
    .unwrap();
    let paths: Vec<&str> = report.files.iter().map(|file| file.path.as_str()).collect();
    assert!(paths.contains(&"pom.xml"));
    assert!(paths.contains(&"modules/api/pom.xml"));
    assert!(paths.contains(&"modules/plugin/pom.xml"));
    assert!(paths.contains(&"modules/plugin/src/main/resources/plugin.yml"));
    assert!(!paths.contains(&"modules/plugin/build.gradle.kts"));

    let root_pom = std::fs::read_to_string(dir.path().join("pom.xml")).unwrap();
    assert!(root_pom.contains("<packaging>pom</packaging>"));
    assert!(root_pom.contains("<module>modules/api</module>"));
    let plugin_pom = std::fs::read_to_string(dir.path().join("modules/plugin/pom.xml")).unwrap();
    assert!(plugin_pom.contains("<artifactId>sky-wars-api</artifactId>"));
    assert!(plugin_pom.contains("<artifactId>maven-shade-plugin</artifactId>"));
    assert!(plugin_pom.contains("<artifactId>paper-api</artifactId>"));
}

#[test]
fn nms_projects_use_the_verified_paperweight_bundle_and_mapping_rules() {
    let legacy_dir = TempDir::new().unwrap();
    let mut legacy = config();
    legacy.architecture = Architecture::Nms;
    generate(
        &legacy,
        &embedded_registry(),
        &embedded_catalog(),
        legacy_dir.path(),
    )
    .unwrap();
    let legacy_build = std::fs::read_to_string(legacy_dir.path().join("build.gradle.kts")).unwrap();
    assert!(legacy_build.contains("io.papermc.paperweight.userdev"));
    assert!(legacy_build.contains("paperDevBundle(\"1.21.11-R0.1-SNAPSHOT\")"));
    assert!(!legacy_build.contains("compileOnly(\"io.papermc.paper:paper-api"));
    assert!(legacy_build.contains("dependsOn(tasks.reobfJar)"));
    assert!(legacy_dir.path().join("docs/NMS.md").exists());
    let settings = std::fs::read_to_string(legacy_dir.path().join("settings.gradle.kts")).unwrap();
    assert!(settings.contains("maven(\"https://repo.papermc.io/repository/maven-public/\")"));

    let modern_dir = TempDir::new().unwrap();
    let mut modern = config();
    modern.architecture = Architecture::Nms;
    modern.minecraft_version = "26.3".to_owned();
    modern.build.java_version = JavaVersion::Java25;
    generate(
        &modern,
        &embedded_registry(),
        &embedded_catalog(),
        modern_dir.path(),
    )
    .unwrap();
    let modern_build = std::fs::read_to_string(modern_dir.path().join("build.gradle.kts")).unwrap();
    assert!(modern_build.contains("paperDevBundle(\"26.3.build.273-stable\")"));
    assert!(!modern_build.contains("dependsOn(tasks.reobfJar)"));
    let guide = std::fs::read_to_string(modern_dir.path().join("docs/NMS.md")).unwrap();
    assert!(guide.contains("no requiere"));
}

#[test]
fn multi_module_nms_installs_paperweight_only_in_the_plugin_module() {
    let dir = TempDir::new().unwrap();
    let mut project = config();
    project.architecture = Architecture::MultiModuleNms;
    generate(
        &project,
        &embedded_registry(),
        &embedded_catalog(),
        dir.path(),
    )
    .unwrap();

    let api_build =
        std::fs::read_to_string(dir.path().join("modules/api/build.gradle.kts")).unwrap();
    let plugin_build =
        std::fs::read_to_string(dir.path().join("modules/plugin/build.gradle.kts")).unwrap();
    assert!(!api_build.contains("paperweight"));
    assert!(plugin_build.contains("paperweight"));
    assert!(plugin_build.contains("paperDevBundle(\"1.21.11-R0.1-SNAPSHOT\")"));
    assert!(dir.path().join("docs/NMS.md").exists());
}

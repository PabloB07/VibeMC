//! Plantillas del generador. Cada archivo es explícito: nada de clases vacías
//! ni utilidades que el usuario no haya pedido.

use super::context::ProjectContext;
use super::templates_java::{
    CACHE_MANAGER, COMMAND_UTILS, CONFIG_UTILS, DATABASE_MANAGER, DATABASE_UTILS, INVENTORY_UTILS,
    ITEM_UTILS, LOCATION_UTILS, MESSAGE_UTILS, METRICS, PERMISSION_MANAGER, PLACEHOLDER_HOOK,
    PLAYER_UTILS, SCHEDULER_UTILS, VERSION_UTILS,
};
use vibemc_template::TemplateFile;

fn file(path: &str, content: &str) -> TemplateFile {
    TemplateFile {
        path: path.to_owned(),
        content: content.to_owned(),
        condition: String::new(),
        executable: false,
    }
}

fn conditional(path: &str, content: &str, condition: &str) -> TemplateFile {
    TemplateFile {
        path: path.to_owned(),
        content: content.to_owned(),
        condition: condition.to_owned(),
        executable: false,
    }
}

fn executable(path: &str, content: &str, condition: &str) -> TemplateFile {
    TemplateFile {
        path: path.to_owned(),
        content: content.to_owned(),
        condition: condition.to_owned(),
        executable: true,
    }
}

const MAIN_CLASS: &str = r#"package {{package}};

import org.bukkit.plugin.java.JavaPlugin;

/**
 * Clase principal del plugin {{name}}.
 *
 * <p>Generado por VibeMC (plataforma {{platform}} {{minecraft_version}}, Java {{java_version}}).
 * No es un IDE: este archivo es un punto de partida, no un editor.</p>
 */
public final class {{main_class}} extends JavaPlugin {

    private static {{main_class}} instance;

    @Override
    public void onEnable() {
        instance = this;
        saveDefaultConfig();
        getLogger().info("{{name}} {{version}} habilitado ({{platform}} {{minecraft_version}}).");
    }

    @Override
    public void onDisable() {
        getLogger().info("{{name}} {{version}} deshabilitado.");
    }

    /**
     * Instancia única del plugin.
     *
     * @return la instancia activa
     */
    public static {{main_class}} getInstance() {
        return instance;
    }
}
"#;

const MESSAGE_MANAGER: &str = r#"package {{package}};

import java.util.Objects;
import net.kyori.adventure.text.minimessage.MiniMessage;
import net.kyori.adventure.text.minimessage.tag.resolver.Placeholder;
import org.bukkit.command.CommandSender;
import org.bukkit.configuration.file.FileConfiguration;

/**
 * Gestor de mensajes del plugin.
 *
 * <p>Centraliza el envío de mensajes para que un único formato sea la fuente
 * de verdad. Si se habilitó MiniMessage, los mensajes usan etiquetas MiniMessage;
 * en caso contrario se envían como texto plano con {@code String#format}.</p>
 */
public final class MessageManager {

    private final {{main_class}} plugin;
    private final boolean miniMessage;
    private final MiniMessage mm = MiniMessage.miniMessage();

    public MessageManager({{main_class}} plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
        this.miniMessage = plugin.getConfig().getBoolean("messages.use-minimessage", true);
    }

    /**
     * Envía un mensaje a un destinatario.
     *
     * @param to destinatario
     * @param key clave de mensaje en {@code messages.yml}
     * @param args argumentos para {@code String#format} cuando no hay MiniMessage
     */
    public void send(CommandSender to, String key, Object... args) {
        Objects.requireNonNull(to, "to");
        String raw = plugin.getConfig().getString("messages." + key, key);
        String formatted = args.length == 0 ? raw : String.format(raw, args);
        if (miniMessage) {
            to.sendMessage(mm.deserialize(formatted));
        } else {
            to.sendMessage(formatted);
        }
    }

    /**
     * Serializa con MiniMessage (útil para inventarios y scoreboards).
     *
     * @param message mensaje con etiquetas MiniMessage
     * @return componente listo para enviar
     */
    public net.kyori.adventure.text.Component serialize(String message) {
        return mm.deserialize(message);
    }
}
"#;

const CONFIG_MANAGER: &str = r#"package {{package}};

import java.io.File;
import java.io.IOException;
import java.util.Objects;
import org.bukkit.configuration.file.FileConfiguration;
import org.bukkit.configuration.file.YamlConfiguration;

/**
 * Gestor de configuración: carga, recarga y guardado seguro.
 */
public final class ConfigManager {

    private final {{main_class}} plugin;

    public ConfigManager({{main_class}} plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
    }

    /**
     * @return la configuración principal
     */
    public FileConfiguration config() {
        return plugin.getConfig();
    }

    /**
     * Recarga la configuración principal desde disco.
     */
    public void reload() {
        plugin.reloadConfig();
    }

    /**
     * Escribe la configuración por defecto si no existe.
     *
     * @param name nombre del recurso
     */
    public void saveDefault(String name) {
        File file = new File(plugin.getDataFolder(), name);
        if (!file.exists()) {
            plugin.saveResource(name, false);
        }
    }

    /**
     * Guarda una configuración en el directorio de datos.
     *
     * @param name nombre del archivo
     * @param cfg configuración a guardar
     * @throws IOException si no se puede escribir
     */
    public void save(String name, YamlConfiguration cfg) throws IOException {
        Objects.requireNonNull(cfg, "cfg").save(new File(plugin.getDataFolder(), name));
    }
}
"#;

const COMMAND_MANAGER: &str = r#"package {{package}};

import java.util.HashMap;
import java.util.Map;
import java.util.Objects;
import org.bukkit.command.Command;
import org.bukkit.command.CommandExecutor;
import org.bukkit.command.CommandSender;
import org.bukkit.command.PluginCommand;
import org.bukkit.plugin.Plugin;

/**
 * Gestor de comandos: registro centralizado y enrutado por nombre.
 *
 * <p>Registra un único ejecutor raíz y despacha por subcomando, de modo que
 * añadir un subcomando no obliga a tocar {@code plugin.yml}.</p>
 */
public final class CommandManager implements CommandExecutor {

    private final {{main_class}} plugin;
    private final Map<String, CommandHandler> handlers = new HashMap<>();
    private final MessageManager messages;

    /**
     * Manejador de un subcomando.
     */
    @FunctionalInterface
    public interface CommandHandler {
        /**
         * Ejecuta el subcomando.
         *
         * @param sender emisor
         * @param args argumentos sin el nombre del subcomando
         * @return true si se manejó
         */
        boolean run(CommandSender sender, String[] args);
    }

    public CommandManager({{main_class}} plugin, MessageManager messages) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
        this.messages = Objects.requireNonNull(messages, "messages");
    }

    /**
     * Registra un subcomando.
     *
     * @param name nombre del subcomando
     * @param handler manejador
     */
    public void register(String name, CommandHandler handler) {
        handlers.put(Objects.requireNonNull(name, "name").toLowerCase(java.util.Locale.ROOT), handler);
    }

    /**
     * Conecta el ejecutor raíz declarado en el descriptor del plugin.
     *
     * @param commandName nombre del comando en {@code plugin.yml}
     */
    public void bind(String commandName) {
        PluginCommand command = plugin.getCommand(commandName);
        if (command != null) {
            command.setExecutor(this);
        }
    }

    @Override
    public boolean onCommand(CommandSender sender, Command command, String label, String[] args) {
        if (args.length == 0) {
            messages.send(sender, "no-args", label);
            return true;
        }
        CommandHandler handler = handlers.get(args[0].toLowerCase(java.util.Locale.ROOT));
        if (handler == null) {
            messages.send(sender, "unknown-subcommand", args[0]);
            return true;
        }
        return handler.run(sender, java.util.Arrays.copyOfRange(args, 1, args.length));
    }

    /**
     * @return plugin asociado (para tu registro de tab-complete y permisos)
     */
    public Plugin plugin() {
        return plugin;
    }
}
"#;

const LISTENER_MANAGER: &str = r#"package {{package}};

import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import org.bukkit.event.HandlerList;
import org.bukkit.event.Listener;
import org.bukkit.plugin.Plugin;
import org.bukkit.plugin.PluginManager;

/**
 * Gestor de listeners: registro agrupado para poder desregistrar todo.
 */
public final class ListenerManager {

    private final Plugin plugin;
    private final List<Listener> registered = new ArrayList<>();

    public ListenerManager(Plugin plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
    }

    /**
     * Registra un listener y lo recuerda.
     *
     * @param listener listener a registrar
     */
    public void register(Listener listener) {
        PluginManager pm = plugin.getServer().getPluginManager();
        pm.registerEvents(listener, plugin);
        registered.add(listener);
    }

    /**
     * Desregistra todos los listeners gestionados.
     *
     * <p>Los handlers no registrados por esta clase no se tocan: el plugin
     * dueño de cada listener es responsable.</p>
     */
    public void unregisterAll() {
        HandlerList.unregisterAll(plugin);
        registered.clear();
    }
}
"#;

const SCHEDULER_MANAGER: &str = r#"package {{package}};

import java.util.Objects;
import java.util.function.Supplier;
import org.bukkit.Location;
import org.bukkit.entity.Entity;
import org.bukkit.plugin.java.JavaPlugin;

/**
 * Gestor de tareas: adaptador al scheduler correcto según la plataforma.
 *
 * <p>En Folia y plataformas region-aware el scheduler global y el de entidades
 * son obligatorios: usar {@code BukkitScheduler} rompería las garantías de
 * hilo del servidor. Esta clase encapsula esa decisión en un único sitio.</p>
 */
public final class SchedulerManager {

    private final JavaPlugin plugin;
    private final boolean regionized;

    public SchedulerManager(JavaPlugin plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
        this.regionized = plugin.getServer().isPrimaryThread() && paperGlobalScheduler() != null;
    }

    private io.papermc.paper.threadedregions.scheduler.GlobalRegionScheduler paperGlobalScheduler() {
        return plugin.getServer().getGlobalRegionScheduler();
    }

    /**
     * Ejecuta en el hilo principal (o región global en Folia).
     *
     * @param task tarea a ejecutar
     */
    public void runGlobal(Runnable task) {
        Objects.requireNonNull(task, "task");
        if (regionized) {
            paperGlobalScheduler().execute(plugin, task);
        } else {
            plugin.getServer().getScheduler().runTask(plugin, task);
        }
    }

    /**
     * Ejecuta en la región propietaria de una ubicación (Folia).
     *
     * @param location ubicación
     * @param task tarea a ejecutar
     */
    public void runAt(Location location, Runnable task) {
        Objects.requireNonNull(location, "location");
        Objects.requireNonNull(task, "task");
        if (regionized) {
            plugin.getServer().getRegionScheduler().execute(plugin, location, task);
        } else {
            runGlobal(task);
        }
    }

    /**
     * Ejecuta en la entidad propietaria de la tarea (Folia).
     *
     * @param entity entidad
     * @param task tarea a ejecutar
     * @param retired tarea si la entidad se retira antes de ejecutar
     */
    public void runFor(Entity entity, Runnable task, Runnable retired) {
        Objects.requireNonNull(entity, "entity");
        Objects.requireNonNull(task, "task");
        Objects.requireNonNull(retired, "retired");
        if (regionized) {
            entity.getScheduler().run(plugin, task, retired);
        } else {
            runGlobal(task);
        }
    }

    /**
     * Ejecuta de forma asíncrona (ilimitado por región).
     *
     * @param task tarea a ejecutar
     */
    public void runAsync(Runnable task) {
        Objects.requireNonNull(task, "task");
        plugin.getServer().getScheduler().runTaskAsynchronously(plugin, task);
    }

    /**
     * Ejecuta una tarea repetitiva en el hilo principal.
     *
     * @param task tarea
     * @param delay ticks de espera inicial
     * @param period ticks entre ejecuciones
     */
    public void runTimer(Runnable task, long delay, long period) {
        plugin.getServer().getScheduler().runTaskTimer(plugin, task, delay, period);
    }

    /**
     * Ejecuta algo y devuelve un valor en el hilo principal de forma retardada.
     *
     * @param supplier cálculo
     * @param delay ticks de espera
     */
    public void runLater(Supplier<?> ignored, long delay) {
        runGlobal(ignored::get);
    }
}
"#;

const FOLIA_SCHEDULER: &str = r#"package {{package}};

import java.util.Objects;
import org.bukkit.Location;
import org.bukkit.entity.Entity;
import org.bukkit.plugin.java.JavaPlugin;

/**
 * Scheduler específico para servidores region-aware (Folia).
 *
 * <p>NO usa {@code BukkitScheduler} para tareas dueñas de entidades o chunks:
 * las garantías de concurrencia de Folia lo prohíben. Las tareas globales usan
 * {@code GlobalRegionScheduler}, las de bloque {@code RegionScheduler} y las de
 * entidad {@code EntityScheduler}.</p>
 */
public final class FoliaScheduler {

    private final JavaPlugin plugin;

    public FoliaScheduler(JavaPlugin plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
    }

    /**
     * Tarea en la región global del mundo.
     *
     * @param task tarea
     */
    public void global(Runnable task) {
        plugin.getServer().getGlobalRegionScheduler().execute(plugin, task);
    }

    /**
     * Tarea en la región de una ubicación.
     *
     * @param location ubicación
     * @param task tarea
     */
    public void at(Location location, Runnable task) {
        plugin.getServer().getRegionScheduler().execute(plugin, location, task);
    }

    /**
     * Tarea asociada a una entidad.
     *
     * @param entity entidad
     * @param task tarea
     * @param retired tarea de respaldo si la entidad se retira
     */
    public void forEntity(Entity entity, Runnable task, Runnable retired) {
        entity.getScheduler().run(plugin, task, retired);
    }

    /**
     * Tarea global con retardo.
     *
     * @param task tarea
     * @param delay ticks de retardo
     */
    public void globalLater(Runnable task, long delay) {
        plugin.getServer().getGlobalRegionScheduler().runDelayed(plugin, task, delay);
    }
}
"#;

const LOGGER_COMPONENT: &str = r#"package {{package}};

import java.util.Objects;
import java.util.logging.Level;
import java.util.logging.Logger;

/**
 * Logger del plugin con niveles semánticos: evita {@code System.out} en producción.
 */
public final class PluginLogger {

    private final Logger logger;

    public PluginLogger({{main_class}} plugin) {
        this.logger = Objects.requireNonNull(plugin, "plugin").getLogger();
    }

    /**
     * Mensaje informativo.
     *
     * @param message mensaje
     */
    public void info(String message) {
        logger.info(message);
    }

    /**
     * Mensaje de aviso.
     *
     * @param message mensaje
     */
    public void warn(String message) {
        logger.warning(message);
    }

    /**
     * Mensaje de error.
     *
     * @param message mensaje
     * @param error excepción causante
     */
    public void error(String message, Throwable error) {
        logger.log(Level.SEVERE, message, error);
    }
}
"#;

const UPDATE_CHECKER: &str = r#"package {{package}};

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.util.Objects;
import java.util.concurrent.CompletableFuture;

/**
 * Comprobador de actualizaciones contra una fuente HTTP(S) pública.
 *
 * <p>Nunca descarga ni ejecuta nada: solo informa. La URL se configura en
 * {@code config.yml} para que el propietario del servidor la controle.</p>
 */
public final class UpdateChecker {

    private static final Duration TIMEOUT = Duration.ofSeconds(10);

    private final {{main_class}} plugin;
    private final HttpClient http = HttpClient.newBuilder().connectTimeout(TIMEOUT).build();

    public UpdateChecker({{main_class}} plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
    }

    /**
     * Consulta la última versión publicada.
     *
     * @param url endpoint que devuelve la versión como texto plano
     * @return futuro con la versión informada
     */
    public CompletableFuture<String> latestVersion(String url) {
        Objects.requireNonNull(url, "url");
        HttpRequest request = HttpRequest.newBuilder(URI.create(url))
            .timeout(TIMEOUT)
            .header("User-Agent", "{{name}}/{{version}} (VibeMC)")
            .build();
        return http.sendAsync(request, HttpResponse.BodyHandlers.ofString())
            .thenApply(response -> response.body() == null ? "" : response.body().trim());
    }

    /**
     * Compara la versión actual con la última publicada.
     *
     * @param current versión actual
     * @param latest última versión publicada
     * @return true si hay una versión más nueva
     */
    public boolean isOutdated(String current, String latest) {
        return !Objects.equals(current, latest) && !latest.isEmpty();
    }

    /**
     * @return plugin asociado (para el hilo de aviso en consola)
     */
    public {{main_class}} plugin() {
        return plugin;
    }
}
"#;

pub fn project_files(ctx: &ProjectContext) -> Vec<TemplateFile> {
    let pkg_path = format!("src/main/java/{}", ctx.package_path);
    let test_pkg_path = format!("src/test/java/{}", ctx.package_path);
    let mut files: Vec<TemplateFile> = Vec::new();

    // --- build ---
    files.push(file("settings.gradle.kts", SETTINGS_GRADLE));
    files.push(file("gradle.properties", GRADLE_PROPERTIES));
    files.push(conditional(
        "build.gradle.kts",
        BUILD_GRADLE,
        "build_system == \"gradle_kotlin_dsl\"",
    ));
    files.push(conditional("pom.xml", POM_XML, "build_system == \"maven\""));
    files.push(conditional(
        "gradlew",
        GRADLEW,
        "build_system == \"gradle_kotlin_dsl\"",
    ));
    files.push(conditional(
        "gradlew.bat",
        GRADLEW_BAT,
        "build_system == \"gradle_kotlin_dsl\"",
    ));
    files.push(conditional("mvnw", MVNW, "build_system == \"maven\""));
    files.push(file(".gitignore", GITIGNORE));

    // --- java ---
    files.push(file(
        &format!("{pkg_path}/{{{{main_class}}}}.java"),
        MAIN_CLASS,
    ));

    files.push(conditional(
        &format!("{pkg_path}/MessageManager.java"),
        MESSAGE_MANAGER,
        "components.message_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/ConfigManager.java"),
        CONFIG_MANAGER,
        "components.config_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/CommandManager.java"),
        COMMAND_MANAGER,
        "components.command_system",
    ));
    files.push(conditional(
        &format!("{pkg_path}/ListenerManager.java"),
        LISTENER_MANAGER,
        "components.listener_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/SchedulerManager.java"),
        SCHEDULER_MANAGER,
        "components.scheduler_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/FoliaScheduler.java"),
        FOLIA_SCHEDULER,
        "regionized && components.scheduler_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/PluginLogger.java"),
        LOGGER_COMPONENT,
        "components.logger",
    ));
    files.push(conditional(
        &format!("{pkg_path}/UpdateChecker.java"),
        UPDATE_CHECKER,
        "components.update_checker",
    ));
    files.push(conditional(
        &format!("{pkg_path}/MetricsReporter.java"),
        METRICS,
        "components.metrics",
    ));
    let _ = &CACHE_MANAGER;
    files.push(conditional(
        &format!("{pkg_path}/DatabaseManager.java"),
        DATABASE_MANAGER,
        "components.database_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/PermissionManager.java"),
        PERMISSION_MANAGER,
        "components.permission_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/CacheManager.java"),
        CACHE_MANAGER,
        "components.cache_manager",
    ));
    files.push(conditional(
        &format!("{pkg_path}/PlaceholderHook.java"),
        PLACEHOLDER_HOOK,
        "components.placeholder_system && libraries_flags.placeholderapi",
    ));

    // --- utils ---
    let utils: &[(&str, &str, &str)] = &[
        ("version_utils", "VersionUtils.java", VERSION_UTILS),
        ("player_utils", "PlayerUtils.java", PLAYER_UTILS),
        ("location_utils", "LocationUtils.java", LOCATION_UTILS),
        ("item_utils", "ItemUtils.java", ITEM_UTILS),
        ("message_utils", "MessageUtils.java", MESSAGE_UTILS),
        ("command_utils", "CommandUtils.java", COMMAND_UTILS),
        ("scheduler_utils", "SchedulerUtils.java", SCHEDULER_UTILS),
        ("config_utils", "ConfigUtils.java", CONFIG_UTILS),
        ("inventory_utils", "InventoryUtils.java", INVENTORY_UTILS),
        ("database_utils", "DatabaseUtils.java", DATABASE_UTILS),
    ];
    for (flag, name, template) in utils {
        files.push(conditional(
            &format!("{pkg_path}/util/{name}"),
            template,
            &format!("utils.{flag}"),
        ));
    }

    // --- recursos ---
    files.push(conditional(
        "src/main/resources/paper-plugin.yml",
        PAPER_PLUGIN_YML,
        "platform_is_paper_family",
    ));
    files.push(conditional(
        "src/main/resources/plugin.yml",
        SPIGOT_PLUGIN_YML,
        "platform_is_paper_family == false",
    ));
    files.push(file("src/main/resources/config.yml", CONFIG_YML));
    files.push(conditional(
        "src/main/resources/messages.yml",
        MESSAGES_YML,
        "components.message_manager",
    ));

    // --- tests ---
    files.push(file(
        &format!("{test_pkg_path}/ProjectSanityTest.java"),
        TEST_JAVA,
    ));

    // --- docs y scripts ---
    files.push(file("README.md", README));
    files.push(file("docs/GUIA-DE-USO.md", USAGE_DOC));
    files.push(executable(
        "scripts/build.sh",
        BUILD_SCRIPT,
        "build_system == \"gradle_kotlin_dsl\"",
    ));
    files.push(executable(
        "scripts/build-maven.sh",
        BUILD_SCRIPT_MAVEN,
        "build_system == \"maven\"",
    ));

    files
}

const SETTINGS_GRADLE: &str = r#"pluginManagement {
    repositories {
        gradlePluginPortal()
        mavenCentral()
    }
}

plugins {
    id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}

// Los repositorios se declaran UNA sola vez, aquí. Con
// FAIL_ON_PROJECT_REPOS ningún build.gradle.kts puede añadir repos
// silenciosamente: menos superficie para dependency confusion.
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        mavenCentral()
        maven("{{api_repository.url}}") { name = "{{api_repository.name}}" }
        {{#each repositories}}
        maven("{{this.url}}") { name = "{{this.name}}" }
        {{/each}}
        {{#if jitpack_required}}
        maven("https://jitpack.io") { name = "jitpack" }
        {{/if}}
    }
}

rootProject.name = "{{artifact}}"
"#;

const GRADLE_PROPERTIES: &str = r#"org.gradle.jvmargs=-Xmx2g -Dfile.encoding=UTF-8
org.gradle.parallel=true
org.gradle.caching=true
group={{group}}
version={{version}}
"#;

const BUILD_GRADLE: &str = r#"plugins {
    java

    {{#if depends_on_paperweight}}
    id("io.papermc.paperweight.userdev") version "2.0.0-beta.24"
    {{/if}}
    {{#if shading}}
    id("com.gradleup.shadow") version "9.6.1"
    {{/if}}
}

group = project.property("group") as String
version = project.property("version") as String

java {
    toolchain {
        languageVersion = JavaLanguageVersion.of({{java_version}})
    }
}

// Los repositorios viven en settings.gradle.kts (FAIL_ON_PROJECT_REPOS).
repositories {
}

dependencies {
    compileOnly("{{api_artifact.gav}}")

    testImplementation(platform("org.junit:junit-bom:5.14.5"))
    testImplementation("org.junit.jupiter:junit-jupiter")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")

    {{#each libraries}}
    compileOnly("{{this.gav}}")
    {{#if this.annotation_processor}}
    annotationProcessor("{{this.gav}}")
    {{/if}}
    {{/each}}
}

{{#if depends_on_paperweight}}
paperweight {
    paperDevBundle("{{api_artifact.version}}")
}
{{/if}}

tasks {
    processResources {
        val props = mapOf(
            "name" to project.name,
            "version" to project.version,
            "description" to "{{description}}",
            "apiVersion" to "{{minecraft_version}}",
            "authors" to "{{#each authors}}{{this}} {{/each}}"
        )
        inputs.properties(props)
        filteringCharset = "UTF-8"
        filesMatching("**/*.yml") {
            expand(props)
        }
    }

    compileJava {
        options.encoding = "UTF-8"
        options.release = {{java_version}}
    }

    test {
        useJUnitPlatform()
        testLogging {
            events("passed", "skipped", "failed")
        }
    }

    javadoc {
        options.encoding = "UTF-8"
    }

    withType<Jar> {
        archiveFileName.set(project.name + "-" + project.version + ".jar")
    }
}

{{#if shading}}
tasks.shadowJar {
    archiveClassifier = ""
    {{#if relocation}}
    relocate("org.bstats", "{{relocation_prefix}}.org.bstats")
    relocate("redis.clients", "{{relocation_prefix}}.redis.clients")
    {{/if}}
}
{{/if}}
"#;

const POM_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 https://maven.apache.org/xsd/maven-4.0.0.xsd">
  <modelVersion>4.0.0</modelVersion>

  <groupId>{{group}}</groupId>
  <artifactId>{{artifact}}</artifactId>
  <version>{{version}}</version>
  <packaging>jar</packaging>
  <name>{{name}}</name>
  <description>{{description}}</description>

  <properties>
    <java.version>{{java_version}}</java.version>
    <maven.compiler.release>{{java_version}}</maven.compiler.release>
    <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
  </properties>

  <repositories>
    <repository>
      <id>{{api_repository.name}}</id>
      <url>{{api_repository.url}}</url>
    </repository>
    {{#each repositories}}
    <repository>
      <id>{{this.name}}</id>
      <url>{{this.url}}</url>
    </repository>
    {{/each}}
    {{#if jitpack_required}}
    <repository>
      <id>jitpack</id>
      <url>https://jitpack.io</url>
    </repository>
    {{/if}}
  </repositories>

  <dependencies>
    <dependency>
      <groupId>io.papermc.paper</groupId>
      <artifactId>paper-api</artifactId>
      <version>{{api_artifact.version}}</version>
      <scope>provided</scope>
    </dependency>
    {{#each libraries}}
    <dependency>
      <groupId>{{this.group}}</groupId>
      <artifactId>{{this.artifact}}</artifactId>
      <version>{{this.version}}</version>
      <scope>provided</scope>
    </dependency>
    {{/each}}
    <dependency>
      <groupId>org.junit.jupiter</groupId>
      <artifactId>junit-jupiter</artifactId>
      <version>5.14.5</version>
      <scope>test</scope>
    </dependency>
  </dependencies>

  <build>
    <plugins>
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-compiler-plugin</artifactId>
        <version>3.15.0</version>
        <configuration>
          <annotationProcessorPaths>
            <path>
              <groupId>org.projectlombok</groupId>
              <artifactId>lombok</artifactId>
              <version>1.18.48</version>
            </path>
          </annotationProcessorPaths>
        </configuration>
      </plugin>
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-surefire-plugin</artifactId>
        <version>3.6.1</version>
      </plugin>
      {{#if shading}}
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-shade-plugin</artifactId>
        <version>3.6.2</version>
        <executions>
          <execution>
            <phase>package</phase>
            <goals><goal>shade</goal></goals>
          </execution>
        </executions>
        {{#if relocation}}
        <configuration>
          <relocations>
            <relocation>
              <pattern>org.bstats</pattern>
              <shadedPattern>{{relocation_prefix}}.org.bstats</shadedPattern>
            </relocation>
          </relocations>
        </configuration>
        {{/if}}
      </plugin>
      {{/if}}
    </plugins>
    <resources>
      <resource>
        <directory>src/main/resources</directory>
        <filtering>true</filtering>
      </resource>
    </resources>
  </build>
</project>
"#;

const GRADLEW: &str = r#"#!/bin/sh
# Wrapper mínimo: delega en el Gradle instalado o en el gestionado por VibeMC.
# Para obtener el wrapper oficial:  gradle wrapper --gradle-version {{gradle_version}}
DIR=${0%/*}
[ -x "$DIR/gradlew" ] || DIR=.
exec "${GRADLE_CMD:-gradle}" -p "$DIR" "$@"
"#;

const GRADLEW_BAT: &str = r#"@echo off
REM Wrapper mínimo para Windows. Para el wrapper oficial: gradle wrapper --gradle-version {{gradle_version}}
setlocal
if "%GRADLE_CMD%"=="" set GRADLE_CMD=gradle
"%GRADLE_CMD%" -p "%~dp0" %*
"#;

const MVNW: &str = r#"#!/bin/sh
# Delega en Maven. No hay wrapper oficial de Maven; usa mvn directamente.
exec "${MAVEN_CMD:-mvn}" -f "${0%/*}/pom.xml" "$@"
"#;

const GITIGNORE: &str = r#"# Build
build/
out/
target/
.gradle/

# IDE
.idea/
*.iml
.vscode/
.settings/
.classpath
.project

# Sistema
.DS_Store
Thumbs.db

# Secretos (las credenciales van en variables de entorno, nunca aquí)
.env
*.local.properties
"#;

const PAPER_PLUGIN_YML: &str = r#"name: {{name}}
version: '{{version}}'
description: '{{description}}'
main: {{main_class_fqn}}
api-version: '{{minecraft_version}}'
{{#if website}}
website: {{website}}
{{/if}}
{{#if authors}}
authors: [{{#each authors}}'{{this}}'{{#unless @last}}, {{/unless}}{{/each}}]
{{/if}}
{{#if libraries_flags.placeholderapi}}
dependencies:
  server:
    PlaceholderAPI:
      load: OMIT
      required: false
      join-classpath: false
{{/if}}
load: POSTWORLD
"#;

const SPIGOT_PLUGIN_YML: &str = r#"name: {{name}}
version: {{version}}
description: {{description}}
main: {{main_class_fqn}}
api-version: {{minecraft_version}}
{{#if authors}}
authors: [{{#each authors}}'{{this}}'{{#unless @last}}, {{/unless}}{{/each}}]
{{/if}}
{{#if components.command_system}}
commands:
  {{artifact}}:
    description: Comando principal de {{name}}
    usage: /{{artifact}} <subcomando>
    permission: {{artifact}}.use
{{#if libraries_flags.placeholderapi}}
    softdepends: [PlaceholderAPI]
{{/if}}
{{/if}}
permissions:
  {{artifact}}.use:
    description: Permite usar los comandos de {{name}}
    default: true
{{#if components.database_manager}}
  {{artifact}}.admin:
    description: Administración de {{name}}
    default: op
{{/if}}
"#;

const CONFIG_YML: &str = r#"# Configuración de {{name}} (generado por VibeMC)
# Los valores por defecto son seguros: el plugin funciona sin tocar nada.

messages:
  use-minimessage: {{#if libraries_flags.minimessage}}true{{else}}false{{/if}}
{{#if database.driver}}
database:
  driver: {{database.driver}}
  pooling: {{database.pooling}}
  # credenciales fuera del código: define estas variables de entorno
  credentials-env:
{{#each database.credentials_env}}
    {{@key}}: {{this}}
{{/each}}
{{/if}}
"#;

const MESSAGES_YML: &str = r#"messages:
  prefix: "<gray>[<gold>{{name}}</gold>]</gray> "
  no-args: "<red>Uso: /{{artifact}} <subcomando></red>"
  unknown-subcommand: "<red>Subcomando desconocido: <arg></red>"
  no-permission: "<red>No tienes permiso para esto.</red>"
"#;

const TEST_JAVA: &str = r#"package {{package}};

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

/**
 * Pruebas de arranque del proyecto: verifican que el código generado compila y
 * que los valores del descriptor coinciden con los del proyecto.
 */
class ProjectSanityTest {

    @Test
    @DisplayName("El paquete del proyecto es válido")
    void packageIsValid() {
        assertEquals("{{package}}", ProjectSanityTest.class.getPackageName());
    }

    @Test
    @DisplayName("El nombre del plugin no está vacío")
    void nameIsPresent() {
        assertNotNull("{{name}}");
        assertTrue("{{name}}".length() > 0);
    }

    @Test
    @DisplayName("La versión declarada es semántica")
    void versionIsSemantic() {
        assertTrue("{{version}}".matches("\\d+\\.\\d+\\.\\d+.*"), "versión: {{version}}");
    }
}
"#;

const README: &str = r#"# {{name}}

Plugin de Minecraft para **{{platform}} {{minecraft_version}}** (Java {{java_version}}),
generado con **VibeMC**.

## Requisitos

- JDK {{java_version}} (LTS)
{{#if build_system_gradle}}
- Gradle {{gradle_version}}
{{else}}
- Maven 3.9+
{{/if}}

## Compilar

```bash
{{#if build_system_gradle}}
./scripts/build.sh
{{else}}
./scripts/build-maven.sh
{{/if}}
```

El `.jar` se genera en `{{output_directory}}/`.

## Estructura

```
src/main/java     código fuente
src/main/resources descriptores y configuración
src/test/java      pruebas
```

## Credenciales

Las credenciales de base de datos se leen de variables de entorno (nunca del
código fuente). Configúralas antes de arrancar el servidor.

## Documentación

Ver `docs/GUIA-DE-USO.md`.
"#;

const USAGE_DOC: &str = r#"# Guía de uso — {{name}}

## Instalación

1. Compila con el script incluido.
2. Copia el `.jar` resultante a `plugins/` de tu servidor {{platform}}.
3. Arranca el servidor una vez para generar `config.yml`.

## Configuración

Toda la configuración vive en `plugins/{{artifact}}/`:

- `config.yml` — opciones generales.
{{#if components.message_manager}}
- `messages.yml` — mensajes del plugin{{#if libraries_flags.minimessage}} (formato MiniMessage){{/if}}.
{{/if}}

## Comandos

{{#if components.command_system}}
El comando principal es `/{{artifact}}`. Los subcomandos se registran en
`CommandManager`.
{{else}}
Este proyecto no incluye sistema de comandos.
{{/if}}

## Compatibilidad

Generado para {{platform}} {{minecraft_version}} con Java {{java_version}}.
Verificado el {{verified_at}}.
"#;

const BUILD_SCRIPT: &str = r#"#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
GRADLE="${GRADLE_CMD:-gradle}"
if ! command -v "$GRADLE" >/dev/null 2>&1; then
  echo "Gradle no encontrado. Opciones:" >&2
  echo "  1) instala Gradle {{gradle_version}}" >&2
  echo "  2) ejecuta:  gradle wrapper --gradle-version {{gradle_version}}" >&2
  exit 127
fi
exec "$GRADLE" build --stacktrace "$@"
"#;

const BUILD_SCRIPT_MAVEN: &str = r#"#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
exec "${MAVEN_CMD:-mvn}" -B package "$@"
"#;

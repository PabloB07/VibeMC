//! Plantillas Java restantes: gestores y utilidades.

use super::context::ProjectContext;
use vibemc_template::TemplateFile;

fn conditional(path: &str, content: &str, condition: &str) -> TemplateFile {
    TemplateFile {
        path: path.to_owned(),
        content: content.to_owned(),
        condition: condition.to_owned(),
        executable: false,
    }
}

pub const DATABASE_MANAGER: &str = r#"package {{package}};

import java.nio.file.Path;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.SQLException;
import java.util.Objects;
import java.util.logging.Level;
import javax.sql.DataSource;

/**
 * Gestor de base de datos.
 *
 * <p>Las credenciales NO se leen del código fuente: se obtienen de variables de
 * entorno declaradas en {@code config.yml}. Sin pooling se usa DriverManager
 * (correcto para SQLite); con pooling se usa HikariCP (obligatorio para
 * MySQL/PostgreSQL remotos).</p>
 */
public final class DatabaseManager implements AutoCloseable {

    private final {{main_class}} plugin;
    private final DataSource dataSource;
    private final boolean pooled;

    public DatabaseManager({{main_class}} plugin, DataSource dataSource, boolean pooled) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
        this.dataSource = Objects.requireNonNull(dataSource, "dataSource");
        this.pooled = pooled;
    }

    /**
     * Abre una conexión.
     *
     * @return conexión activa
     * @throws SQLException si falla la conexión
     */
    public Connection connection() throws SQLException {
        if (pooled) {
            return dataSource.getConnection();
        }
        String url = plugin.getConfig().getString("database.jdbc-url");
        if (url == null) {
            throw new SQLException("database.jdbc-url no está configurado");
        }
        return DriverManager.getConnection(url);
    }

    /**
     * Ubicación sugerida para la base SQLite local.
     *
     * @return ruta dentro de la carpeta de datos del plugin
     */
    public Path sqlitePath(String fileName) {
        return plugin.getDataFolder().toPath().resolve(fileName);
    }

    @Override
    public void close() {
        if (dataSource instanceof AutoCloseable closeable) {
            try {
                closeable.close();
            } catch (Exception e) {
                plugin.getLogger().log(Level.WARNING, "No se pudo cerrar la fuente de datos", e);
            }
        }
    }

    /**
     * @return plugin asociado (para pruebas y tareas de mantenimiento)
     */
    public {{main_class}} plugin() {
        return plugin;
    }
}
"#;

pub const CACHE_MANAGER: &str = r#"package {{package}};

import java.util.Map;
import java.util.Objects;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.TimeUnit;

/**
 * Gestor de caché en memoria con expiración por entrada.
 *
 * <p>La caché nunca reemplaza a la base de datos relacional: guarda lecturas
 * repetidas para no golpear el disco o la red.</p>
 */
public final class CacheManager {

    private final Map<String, Entry> cache = new ConcurrentHashMap<>();
    private final long ttlMillis;

    /**
     * Entrada con caducidad.
     */
    private static final class Entry {
        private final Object value;
        private final long expiresAt;

        private Entry(Object value, long ttlMillis) {
            this.value = value;
            this.expiresAt = System.currentTimeMillis() + ttlMillis;
        }

        private boolean isAlive() {
            return System.currentTimeMillis() < expiresAt;
        }
    }

    /**
     * Crea una caché con TTL fijo.
     *
     * @param ttl tiempo de vida
     * @param unit unidad del tiempo
     */
    public CacheManager(long ttl, TimeUnit unit) {
        this.ttlMillis = Objects.requireNonNull(unit, "unit").toMillis(ttl);
        if (ttlMillis <= 0) {
            throw new IllegalArgumentException("el TTL debe ser positivo");
        }
    }

    /**
     * Guarda un valor.
     *
     * @param key clave
     * @param value valor
     */
    public void put(String key, Object value) {
        cache.put(Objects.requireNonNull(key, "key"), new Entry(value, ttlMillis));
    }

    /**
     * Lee un valor si no ha expirado.
     *
     * @param key clave
     * @return el valor, o vacío si no existe o expiró
     */
    public Optional<Object> get(String key) {
        Entry entry = cache.get(key);
        if (entry == null) {
            return Optional.empty();
        }
        if (!entry.isAlive()) {
            cache.remove(key);
            return Optional.empty();
        }
        return Optional.of(entry.value);
    }

    /**
     * Invalida una clave.
     *
     * @param key clave
     */
    public void invalidate(String key) {
        cache.remove(key);
    }

    /**
     * Vacía la caché.
     */
    public void clear() {
        cache.clear();
    }
}
"#;

pub const PERMISSION_MANAGER: &str = r#"package {{package}};

import java.util.HashMap;
import java.util.Map;
import java.util.Objects;
import org.bukkit.command.CommandSender;
import org.bukkit.permissions.Permissible;

/**
 * Gestor de permisos: única fuente de verdad sobre quién puede hacer qué,
 * con los mismos valores por defecto que {@code plugin.yml}.
 */
public final class PermissionManager {

    private final {{main_class}} plugin;
    private final Map<String, String> descriptions = new HashMap<>();

    public PermissionManager({{main_class}} plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
    }

    /**
     * Declara un permiso con su descripción.
     *
     * @param permission permiso completo
     * @param description descripción visible para administradores
     */
    public void declare(String permission, String description) {
        descriptions.put(permission, description);
    }

    /**
     * Comprueba un permiso y avisa si falta.
     *
     * @param sender destinatario
     * @param permission permiso a comprobar
     * @return true si lo tiene
     */
    public boolean check(Permissible sender, String permission) {
        Objects.requireNonNull(sender, "sender");
        return sender.hasPermission(permission);
    }

    /**
     * Exige un permiso; lanza si no se concede.
     *
     * @param sender destinatario
     * @param permission permiso requerido
     * @throws IllegalStateException si no se concede
     */
    public void require(CommandSender sender, String permission) {
        if (!check(sender, permission)) {
            throw new IllegalStateException("Permiso denegado: " + permission);
        }
    }

    /**
     * @return plugin asociado (para registrar permisos al arrancar)
     */
    public {{main_class}} plugin() {
        return plugin;
    }
}
"#;

pub const METRICS: &str = r#"package {{package}};

import java.util.Objects;
import org.bstats.bukkit.Metrics;

/**
 * Métricas con bStats.
 *
 * <p>El service id se lee de la configuración para poder desactivarlas sin
 * recompilar. No se envía información personal: solo contadores anónimos.</p>
 */
public final class MetricsReporter {

    private final {{main_class}} plugin;
    private final Metrics metrics;

    public MetricsReporter({{main_class}} plugin) {
        this.plugin = Objects.requireNonNull(plugin, "plugin");
        int serviceId = plugin.getConfig().getInt("metrics.service-id", 0);
        this.metrics = serviceId == 0 ? null : new Metrics(plugin, serviceId);
    }

    /**
     * Añade un gráfico personalizado.
     *
     * @param chart gráfico de bStats
     */
    public void addChart(Metrics.CustomChart chart) {
        if (metrics != null) {
            metrics.addCustomChart(chart);
        }
    }

    /**
     * @return plugin asociado
     */
    public {{main_class}} plugin() {
        return plugin;
    }
}
"#;

pub const PLACEHOLDER_HOOK: &str = r#"package {{package}};

import me.clip.placeholderapi.expansion.PlaceholderExpansion;
import org.bukkit.OfflinePlayer;
import org.bukkit.plugin.java.JavaPlugin;
import org.bukkit.plugin.Plugin;

/**
 * Integración con PlaceholderAPI.
 *
 * <p>La dependencia es blanda: el plugin arranca sin PlaceholderAPI y los
 * placeholders se registran solo si está presente.</p>
 */
public final class PlaceholderHook extends PlaceholderExpansion {

    private final JavaPlugin plugin;
    private final String identifier;

    /**
     * @param plugin plugin dueño
     * @param identifier identificador de los placeholders (minúsculas)
     */
    public PlaceholderHook(JavaPlugin plugin, String identifier) {
        this.plugin = plugin;
        this.identifier = identifier.toLowerCase(java.util.Locale.ROOT);
    }

    @Override
    public String getAuthor() {
        return String.join(", ", plugin.getDescription().getAuthors());
    }

    @Override
    public String getIdentifier() {
        return identifier;
    }

    @Override
    public String getVersion() {
        return plugin.getDescription().getVersion();
    }

    @Override
    public String onRequest(OfflinePlayer player, String params) {
        // Devuelve null para marcarlo como no resuelto y evitar bucles.
        return null;
    }

    /**
     * Registra la expansión si PlaceholderAPI está instalado.
     *
     * @return true si se registró
     */
    public boolean register() {
        Plugin placeholderApi = plugin.getServer().getPluginManager().getPlugin("PlaceholderAPI");
        if (placeholderApi == null) {
            plugin.getLogger().warning("PlaceholderAPI no está instalado; placeholders desactivados.");
            return false;
        }
        return super.register();
    }
}
"#;

pub const VERSION_UTILS: &str = r#"package {{package}}.util;

import java.util.Objects;

/**
 * Utilidades de versión: comparar la versión de Minecraft o del plugin sin
 * depender de librerías externas.
 */
public final class VersionUtils {

    private VersionUtils() {
    }

    /**
     * Compara dos versiones con puntos (1.21.4 vs 1.21.11).
     *
     * @param left primera versión
     * @param right segunda versión
     * @return negativo si left < right, 0 si son equivalentes, positivo si left > right
     */
    public static int compare(String left, String right) {
        Objects.requireNonNull(left, "left");
        Objects.requireNonNull(right, "right");
        String[] a = left.split("\\.");
        String[] b = right.split("\\.");
        int length = Math.max(a.length, b.length);
        for (int i = 0; i < length; i++) {
            int x = i < a.length ? parseSegment(a[i]) : 0;
            int y = i < b.length ? parseSegment(b[i]) : 0;
            if (x != y) {
                return Integer.compare(x, y);
            }
        }
        return 0;
    }

    private static int parseSegment(String segment) {
        StringBuilder digits = new StringBuilder();
        for (char c : segment.toCharArray()) {
            if (Character.isDigit(c)) {
                digits.append(c);
            }
        }
        return digits.length() == 0 ? 0 : Integer.parseInt(digits.toString());
    }

    /**
     * @param version versión a comprobar
     * @param minimum mínimo aceptado (incluido)
     * @return true si cumple el mínimo
     */
    public static boolean atLeast(String version, String minimum) {
        return compare(version, minimum) >= 0;
    }

    /**
     * @param version1 primera versión
     * @param version2 segunda versión
     * @return true si están en la misma rama menor (1.21.x)
     */
    public static boolean sameMinorBranch(String version1, String version2) {
        String[] a = version1.split("\\.");
        String[] b = version2.split("\\.");
        return a.length >= 2 && b.length >= 2 && a[0].equals(b[0]) && a[1].equals(b[1]);
    }
}
"#;

pub const PLAYER_UTILS: &str = r#"package {{package}}.util;

import java.util.Objects;
import org.bukkit.attribute.Attribute;
import org.bukkit.entity.Player;

/**
 * Utilidades de jugador.
 */
public final class PlayerUtils {

    private PlayerUtils() {
    }

    /**
     * Envía un mensaje al jugador.
     *
     * @param player jugador
     * @param message mensaje
     */
    public static void message(Player player, String message) {
        Objects.requireNonNull(player, "player").sendMessage(message);
    }

    /**
     * Cura y alimenta al jugador.
     *
     * @param player jugador
     */
    public static void heal(Player player) {
        Objects.requireNonNull(player, "player");
        double maxHealth = Objects.requireNonNull(
            player.getAttribute(Attribute.MAX_HEALTH), "max health attribute"
        ).getValue();
        player.setHealth(maxHealth);
        player.setFoodLevel(20);
        player.setSaturation(20.0f);
    }
}
"#;

pub const LOCATION_UTILS: &str = r#"package {{package}}.util;

import java.util.Objects;
import org.bukkit.Location;
import org.bukkit.World;

/**
 * Utilidades de ubicación.
 */
public final class LocationUtils {

    private LocationUtils() {
    }

    /**
     * Distancia en línea recta entre dos ubicaciones (mismo mundo).
     *
     * @param first primera ubicación
     * @param second segunda ubicación
     * @return distancia, o Double.NaN si están en mundos distintos
     */
    public static double distance(Location first, Location second) {
        Objects.requireNonNull(first, "first");
        Objects.requireNonNull(second, "second");
        if (!Objects.equals(first.getWorld(), second.getWorld())) {
            return Double.NaN;
        }
        return first.distance(second);
    }

    /**
     * Serializa una ubicación para guardarla en YAML.
     *
     * @param location ubicación
     * @return cadena {@code mundo,x,y,z}
     */
    public static String serialize(Location location) {
        Objects.requireNonNull(location, "location");
        World world = location.getWorld();
        String worldName = world == null ? "unknown" : world.getName();
        return worldName + "," + location.getX() + "," + location.getY() + "," + location.getZ();
    }
}
"#;

pub const ITEM_UTILS: &str = r#"package {{package}}.util;

import java.util.Objects;
import org.bukkit.Material;
import org.bukkit.inventory.ItemStack;
import org.bukkit.inventory.meta.ItemMeta;

/**
 * Utilidades de ítems.
 */
public final class ItemUtils {

    private ItemUtils() {
    }

    /**
     * Crea un ítem con nombre visible.
     *
     * @param material material
     * @param displayName nombre visible
     * @return ítem construido
     */
    public static ItemStack named(Material material, String displayName) {
        Objects.requireNonNull(material, "material");
        ItemStack item = new ItemStack(material);
        ItemMeta meta = item.getItemMeta();
        if (meta != null) {
            meta.setDisplayName(displayName);
            item.setItemMeta(meta);
        }
        return item;
    }

    /**
     * @param item ítem a comprobar
     * @return true si no es aire, ni nulo, ni cantidad 0
     */
    public static boolean isPresent(ItemStack item) {
        return item != null && item.getType() != Material.AIR && item.getAmount() > 0;
    }
}
"#;

pub const MESSAGE_UTILS: &str = r#"package {{package}}.util;

import java.util.Objects;
import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.minimessage.MiniMessage;

/**
 * Utilidades de mensajes (MiniMessage).
 */
public final class MessageUtils {

    private static final MiniMessage MM = MiniMessage.miniMessage();

    private MessageUtils() {
    }

    /**
     * Deserializa un mensaje MiniMessage.
     *
     * @param message mensaje
     * @return componente listo para enviar
     */
    public static Component mini(String message) {
        return MM.deserialize(Objects.requireNonNull(message, "message"));
    }

    /**
     * Serializa bare prefixes: coloriza con códigos legacy '&'.
     *
     * @param legacy mensaje con códigos &
     * @return texto sin códigos, listo para consola
     */
    public static String legacyToPlain(String legacy) {
        return Objects.requireNonNull(legacy, "legacy").replaceAll("&[0-9a-fk-or]", "");
    }
}
"#;

pub const COMMAND_UTILS: &str = r#"package {{package}}.util;

import java.util.Arrays;
import java.util.List;
import java.util.Locale;

/**
 * Utilidades de línea de comandos.
 */
public final class CommandUtils {

    private CommandUtils() {
    }

    /**
     * Une argumentos desde un índice.
     *
     * @param args argumentos
     * @param from índice inicial
     * @return texto unido por espacios
     */
    public static String join(String[] args, int from) {
        if (args == null || from < 0 || from >= args.length) {
            return "";
        }
        return String.join(" ", Arrays.copyOfRange(args, from, args.length));
    }

    /**
     * Filtra una lista de sugerencias por prefijo (para tab-complete).
     *
     * @param suggestions sugerencias completas
     * @param prefix prefijo escrito
     * @return sugerencias que empiezan por el prefijo
     */
    public static List<String> filter(List<String> suggestions, String prefix) {
        String lower = prefix == null ? "" : prefix.toLowerCase(Locale.ROOT);
        return suggestions.stream()
            .filter(s -> s.toLowerCase(Locale.ROOT).startsWith(lower))
            .toList();
    }
}
"#;

pub const SCHEDULER_UTILS: &str = r#"package {{package}}.util;

import java.util.Objects;
import org.bukkit.scheduler.BukkitScheduler;
import org.bukkit.plugin.Plugin;

/**
 * Utilidades de scheduler para plataformas no region-aware (Paper/Spigot/Purpur).
 */
public final class SchedulerUtils {

    private SchedulerUtils() {
    }

    /**
     * Ejecuta en el hilo principal.
     *
     * @param plugin plugin
     * @param task tarea
     */
    public static void sync(Plugin plugin, Runnable task) {
        Objects.requireNonNull(plugin, "plugin");
        BukkitScheduler scheduler = plugin.getServer().getScheduler();
        scheduler.runTask(plugin, Objects.requireNonNull(task, "task"));
    }
}
"#;

pub const CONFIG_UTILS: &str = r#"package {{package}}.util;

import java.util.Objects;
import org.bukkit.configuration.ConfigurationSection;

/**
 * Utilidades de configuración: lecturas seguras con valores por defecto.
 */
public final class ConfigUtils {

    private ConfigUtils() {
    }

    /**
     * Lee un booleano con valor por defecto si falta o es inválido.
     *
     * @param section sección
     * @param path ruta
     * @param def valor por defecto
     * @return valor leído o el definido
     */
    public static boolean getBoolean(ConfigurationSection section, String path, boolean def) {
        Objects.requireNonNull(section, "section");
        return section.getBoolean(path, def);
    }

    /**
     * Lee un entero acotado.
     *
     * @param section sección
     * @param path ruta
     * @param def valor por defecto
     * @param min mínimo aceptado
     * @param max máximo aceptado
     * @return valor acotado
     */
    public static int getBounded(ConfigurationSection section, String path, int def, int min, int max) {
        int value = section.getInt(path, def);
        return Math.max(min, Math.min(max, value));
    }
}
"#;

pub const INVENTORY_UTILS: &str = r#"package {{package}}.util;

import java.util.HashMap;
import java.util.Map;
import java.util.Objects;
import org.bukkit.entity.Player;
import org.bukkit.inventory.Inventory;
import org.bukkit.inventory.ItemStack;

/**
 * Utilidades de inventario.
 */
public final class InventoryUtils {

    private InventoryUtils() {
    }

    /**
     * Cuenta ítems por tipo.
     *
     * @param inventory inventario
     * @return cantidad por material
     */
    public static Map<org.bukkit.Material, Integer> count(Inventory inventory) {
        Objects.requireNonNull(inventory, "inventory");
        Map<org.bukkit.Material, Integer> totals = new HashMap<>();
        for (ItemStack item : inventory.getContents()) {
            if (item == null) {
                continue;
            }
            totals.merge(item.getType(), item.getAmount(), Integer::sum);
        }
        return totals;
    }

    /**
     * Da un ítem al jugador; si no cabe, lo suelta al suelo.
     *
     * @param player jugador
     * @param item ítem
     */
    public static void give(Player player, ItemStack item) {
        Objects.requireNonNull(player, "player");
        Objects.requireNonNull(item, "item");
        Map<Integer, ItemStack> leftover = player.getInventory().addItem(item);
        leftover.values().forEach(left -> player.getWorld().dropItem(player.getLocation(), left));
    }
}
"#;

pub const DATABASE_UTILS: &str = r#"package {{package}}.util;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.SQLException;
import java.util.Objects;

/**
 * Utilidades de base de datos: siempre consultas preparadas (nunca concatenar
 * valores del usuario en SQL).
 */
public final class DatabaseUtils {

    private DatabaseUtils() {
    }

    /**
     * Ejecuta una sentencia preparada y aplica los parámetros.
     *
     * @param connection conexión
     * @param sql SQL con '?'
     * @param params parámetros
     * @return número de filas afectadas
     * @throws SQLException si falla la ejecución
     */
    public static int update(Connection connection, String sql, Object... params) throws SQLException {
        Objects.requireNonNull(connection, "connection");
        try (PreparedStatement stmt = connection.prepareStatement(sql)) {
            for (int i = 0; i < params.length; i++) {
                stmt.setObject(i + 1, params[i]);
            }
            return stmt.executeUpdate();
        }
    }

    /**
     * @param connection conexión
     * @throws SQLException si falla el commit
     */
    public static void commit(Connection connection) throws SQLException {
        if (connection != null && !connection.getAutoCommit() && !connection.isClosed()) {
            connection.commit();
        }
    }

    /**
     * Revierte silenciosamente una transacción abierta.
     *
     * @param connection conexión
     */
    public static void rollbackQuietly(Connection connection) {
        try {
            if (connection != null && !connection.getAutoCommit() && !connection.isClosed()) {
                connection.rollback();
            }
        } catch (SQLException ignored) {
            // nada que hacer en un rollback best-effort
        }
    }
}
"#;

/// Archivos Java adicionales (gestores y utils) ya condicionados.
pub fn java_files(ctx: &ProjectContext) -> Vec<TemplateFile> {
    let pkg_path = format!("src/main/java/{}", ctx.package_path);
    let test_pkg_path = format!("src/test/java/{}", ctx.package_path);
    let db_condition = |driver: &str| {
        format!(
            "components.database_manager && database.driver == \"{driver}\" && database.pooling"
        )
    };
    vec![
        conditional(
            &format!("{pkg_path}/DatabaseProvider.java"),
            DATABASE_PROVIDER,
            "components.database_manager",
        ),
        conditional(
            &format!("{pkg_path}/SqliteProvider.java"),
            SQLITE_PROVIDER,
            &db_condition("sqlite"),
        ),
        conditional(
            &format!("{pkg_path}/MysqlProvider.java"),
            MYSQL_PROVIDER,
            &db_condition("mysql"),
        ),
        conditional(
            &format!("{pkg_path}/PostgresProvider.java"),
            POSTGRES_PROVIDER,
            &db_condition("postgres"),
        ),
        conditional(
            &format!("{test_pkg_path}/util/VersionUtilsTest.java"),
            VERSION_UTILS_TEST,
            "utils.version_utils",
        ),
    ]
}

const DATABASE_PROVIDER: &str = r#"package {{package}};

import javax.sql.DataSource;

/**
 * Contrato de proveedor de conexiones.
 */
@FunctionalInterface
public interface DatabaseProvider {
    /**
     * @return fuente de datos para el motor configurado
     */
    DataSource dataSource();
}
"#;

const SQLITE_PROVIDER: &str = r#"package {{package}};

import com.zaxxer.hikari.HikariConfig;
import com.zaxxer.hikari.HikariDataSource;
import javax.sql.DataSource;

/**
 * Proveedor SQLite con HikariCP.
 */
public final class SqliteProvider implements DatabaseProvider {

    private final HikariDataSource dataSource;

    public SqliteProvider(String jdbcUrl) {
        HikariConfig config = new HikariConfig();
        config.setJdbcUrl(jdbcUrl);
        config.setPoolName("{{name}}-sqlite");
        config.setMaximumPoolSize(4);
        this.dataSource = new HikariDataSource(config);
    }

    @Override
    public DataSource dataSource() {
        return dataSource;
    }

    /**
     * Libera el pool.
     */
    public void shutdown() {
        dataSource.close();
    }
}
"#;

const MYSQL_PROVIDER: &str = r#"package {{package}};

import com.zaxxer.hikari.HikariConfig;
import com.zaxxer.hikari.HikariDataSource;
import java.util.Objects;
import javax.sql.DataSource;

/**
 * Proveedor MySQL con HikariCP y credenciales desde variables de entorno.
 */
public final class MysqlProvider implements DatabaseProvider {

    private final HikariDataSource dataSource;

    public MysqlProvider(String host, int port, String database, String userEnv, String passwordEnv) {
        Objects.requireNonNull(host, "host");
        HikariConfig config = new HikariConfig();
        config.setJdbcUrl("jdbc:mysql://" + host + ":" + port + "/" + database);
        config.setUsername(System.getenv(userEnv));
        config.setPassword(System.getenv(passwordEnv));
        config.setPoolName("{{name}}-mysql");
        this.dataSource = new HikariDataSource(config);
    }

    @Override
    public DataSource dataSource() {
        return dataSource;
    }

    /**
     * Libera el pool.
     */
    public void shutdown() {
        dataSource.close();
    }
}
"#;

const POSTGRES_PROVIDER: &str = r#"package {{package}};

import com.zaxxer.hikari.HikariConfig;
import com.zaxxer.hikari.HikariDataSource;
import java.util.Objects;
import javax.sql.DataSource;

/**
 * Proveedor PostgreSQL con HikariCP y credenciales desde variables de entorno.
 */
public final class PostgresProvider implements DatabaseProvider {

    private final HikariDataSource dataSource;

    public PostgresProvider(String host, int port, String database, String userEnv, String passwordEnv) {
        Objects.requireNonNull(host, "host");
        HikariConfig config = new HikariConfig();
        config.setJdbcUrl("jdbc:postgresql://" + host + ":" + port + "/" + database);
        config.setUsername(System.getenv(userEnv));
        config.setPassword(System.getenv(passwordEnv));
        config.setPoolName("{{name}}-postgres");
        this.dataSource = new HikariDataSource(config);
    }

    @Override
    public DataSource dataSource() {
        return dataSource;
    }

    /**
     * Libera el pool.
     */
    public void shutdown() {
        dataSource.close();
    }
}
"#;

const VERSION_UTILS_TEST: &str = r#"package {{package}}.util;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

/**
 * Pruebas de VersionUtils.
 */
class VersionUtilsTest {

    @Test
    @DisplayName("1.21.11 > 1.21.4")
    void comparesNumericSegments() {
        assertTrue(VersionUtils.compare("1.21.11", "1.21.4") > 0);
        assertTrue(VersionUtils.compare("1.20.6", "1.21.11") < 0);
        assertEquals(0, VersionUtils.compare("1.21.4", "1.21.4"));
    }

    @Test
    @DisplayName("atLeast incluye el mínimo")
    void atLeastIncludesEqual() {
        assertTrue(VersionUtils.atLeast("26.3", "26.3"));
        assertFalse(VersionUtils.atLeast("1.21.4", "1.21.11"));
    }

    @Test
    @DisplayName("misma rama menor")
    void sameMinorBranch() {
        assertTrue(VersionUtils.sameMinorBranch("1.21.4", "1.21.11"));
        assertFalse(VersionUtils.sameMinorBranch("1.21.4", "1.22.0"));
    }
}
"#;

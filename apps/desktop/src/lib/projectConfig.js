import { z } from 'zod';

const componentDefaults = {
  main_class: true,
  command_system: true,
  event_system: true,
  listener_manager: true,
  config_manager: true,
  message_manager: true,
  permission_manager: false,
  scheduler_manager: false,
  database_manager: false,
  cache_manager: false,
  update_checker: false,
  logger: true,
  metrics: false,
  placeholder_system: false,
};

const utilityDefaults = {
  player_utils: true,
  location_utils: true,
  item_utils: true,
  inventory_utils: false,
  message_utils: true,
  command_utils: true,
  scheduler_utils: false,
  config_utils: true,
  database_utils: false,
  version_utils: true,
};

export const defaultValues = {
  name: 'My Plugin',
  description: 'Un plugin de Minecraft creado con VibeMC.',
  version: '1.0.0',
  group: 'dev.example',
  artifact: 'my-plugin',
  package: 'dev.example.myplugin',
  authors: 'VibeMC',
  website: '',
  platform: 'paper',
  minecraft_version: '26.3',
  java_version: 'java25',
  architecture: 'single_module',
  build_system: 'gradle_kotlin_dsl',
  database_driver: 'none',
  cache_backend: 'none',
  components: componentDefaults,
  utils: utilityDefaults,
  libraries: [],
};

export function getMinecraftVersionOptions(registry, platform, javaVersion) {
  const javaMajor = {
    java21: 21,
    java25: 25,
  }[javaVersion];
  if (!javaMajor || !Array.isArray(registry?.platforms)) return [];

  const releases = registry.platforms.find((entry) => entry.platform === platform)?.releases || [];
  return releases.flatMap((release) => {
    const javaMinimum = release.java_minimum ?? release.java_minimum_inferred;
    if (!Number.isInteger(javaMinimum) || javaMinimum < 1 || javaMinimum > javaMajor) return [];
    return [{
      version: release.minecraft_version,
      javaMinimum,
      javaMinimumInferred: release.java_minimum == null,
    }];
  });
}

export const projectSchema = z.object({
  name: z.string().trim()
    .min(1, 'Escribe el nombre del plugin.')
    .max(64, 'El nombre no puede superar 64 caracteres.')
    .regex(/^[A-Za-z0-9][A-Za-z0-9 _.-]*$/, 'Usa letras, números, espacios, puntos, guiones y guiones bajos.')
    .refine((value) => !['con', 'prn', 'aux', 'nul', 'com1', 'com2', 'com3', 'com4', 'com5', 'com6', 'com7', 'com8', 'com9', 'lpt1', 'lpt2', 'lpt3', 'lpt4', 'lpt5', 'lpt6', 'lpt7', 'lpt8', 'lpt9'].includes(value.toLowerCase()), 'Ese nombre está reservado por el sistema.'),
  description: z.string().trim().max(500),
  version: z.string().trim().regex(
    /^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/,
    'Usa una versión SemVer, por ejemplo 1.0.0.',
  ),
  group: z.string().trim()
    .min(1, 'Escribe un group ID.')
    .max(128, 'El group ID no puede superar 128 caracteres.')
    .regex(/^[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*$/, 'Usa segmentos Java separados por puntos.'),
  artifact: z.string().trim()
    .min(1, 'Escribe un artifact ID.')
    .max(128, 'El artifact ID no puede superar 128 caracteres.')
    .regex(/^(?![-._])(?!(?:.*\.\.))[A-Za-z0-9._-]+$/, 'Usa letras, números, puntos, guiones y guiones bajos; no empieces con un signo ni uses dos puntos seguidos.'),
  package: z.string().trim()
    .min(1, 'Escribe un paquete Java.')
    .refine((value) => {
      const segments = value.split('.');
      const reservedRoots = ['java', 'javax', 'sun', 'jdk', 'com.sun', 'org.w3c', 'org.xml'];
      return segments.length >= 2
        && segments.every((segment) => /^[A-Za-z_][A-Za-z0-9_]*$/.test(segment))
        && !reservedRoots.includes(segments[0])
        && !reservedRoots.includes(segments.slice(0, 2).join('.'));
    }, 'Usa al menos dos segmentos Java y evita los paquetes reservados del JDK.'),
  authors: z.string().trim().min(1, 'Añade al menos un autor.'),
  website: z.string().trim(),
  platform: z.enum(['paper', 'folia', 'purpur', 'leaf', 'spigot']),
  minecraft_version: z.string().trim().min(1, 'Escribe la versión de Minecraft.'),
  java_version: z.enum(['java21', 'java25']),
  architecture: z.enum([
    'single_module',
    'multi_module',
    'nms',
    'multi_module_nms',
  ]),
  build_system: z.enum(['gradle_kotlin_dsl', 'maven']),
  database_driver: z.enum(['none', 'sqlite', 'mysql', 'postgres']),
  cache_backend: z.enum(['none', 'in_memory', 'redis']),
  components: z.object(Object.fromEntries(
    Object.keys(componentDefaults).map((key) => [key, z.boolean()]),
  )),
  utils: z.object(Object.fromEntries(
    Object.keys(utilityDefaults).map((key) => [key, z.boolean()]),
  )),
  libraries: z.array(z.enum([
    'lombok',
    'adventure',
    'mini_message',
    'placeholder_api',
    'vault',
    'packet_events',
    'protocol_lib',
    'configurate',
    'hikari_cp',
    'slf4j',
  ])).max(10),
});

export function toProjectConfig(values) {
  return {
    schema_version: 1,
    name: values.name.trim(),
    description: values.description.trim(),
    version: values.version.trim(),
    group: values.group.trim(),
    artifact: values.artifact.trim(),
    package: values.package.trim(),
    platform: values.platform,
    minecraft_version: values.minecraft_version.trim(),
    platform_build: null,
    architecture: values.architecture,
    components: {
      ...values.components,
      database_manager: values.database_driver !== 'none' || values.components.database_manager,
      cache_manager: values.cache_backend !== 'none' || values.components.cache_manager,
    },
    libraries: values.libraries,
    database: {
      driver: values.database_driver,
      pooling: false,
      cache: values.cache_backend,
      credentials_env: {},
      migrations: false,
    },
    utils: values.utils,
    build: {
      system: values.build_system,
      repositories: [],
      shading: false,
      relocation: false,
      output_directory: 'build/libs',
      java_version: { kind: values.java_version },
      gradle_version: null,
      compiler_args: [],
    },
    authors: values.authors.split(',').map((author) => author.trim()).filter(Boolean),
    website: values.website.trim() || null,
  };
}

export const componentOptions = [
  ['command_system', 'Sistema de comandos', 'Registra comandos y argumentos del plugin.'],
  ['event_system', 'Eventos', 'Escucha eventos del servidor Minecraft.'],
  ['listener_manager', 'Gestor de listeners', 'Organiza y registra listeners.'],
  ['config_manager', 'Gestor de configuración', 'Carga la configuración del plugin.'],
  ['message_manager', 'Gestor de mensajes', 'Centraliza mensajes y traducciones.'],
  ['permission_manager', 'Gestor de permisos', 'Añade utilidades para permisos.'],
  ['scheduler_manager', 'Gestor de tareas', 'Programa tareas compatibles con la plataforma.'],
  ['database_manager', 'Gestor de base de datos', 'Acceso y operaciones de base de datos.'],
  ['cache_manager', 'Gestor de caché', 'Caché local o Redis.'],
  ['update_checker', 'Comprobador de actualizaciones', 'Comprueba si hay nuevas versiones.'],
  ['logger', 'Logger', 'Logging estructurado para el plugin.'],
  ['metrics', 'Métricas', 'Instrumentación y métricas del plugin.'],
  ['placeholder_system', 'Placeholders', 'Integración con placeholders.'],
];

export const utilityOptions = [
  ['player_utils', 'Jugadores'],
  ['location_utils', 'Ubicaciones'],
  ['item_utils', 'Objetos'],
  ['inventory_utils', 'Inventarios'],
  ['message_utils', 'Mensajes'],
  ['command_utils', 'Comandos'],
  ['scheduler_utils', 'Tareas'],
  ['config_utils', 'Configuración'],
  ['database_utils', 'Base de datos'],
  ['version_utils', 'Versiones'],
];

export const libraryOptions = [
  ['adventure', 'Adventure'],
  ['mini_message', 'MiniMessage'],
  ['lombok', 'Lombok'],
  ['placeholder_api', 'PlaceholderAPI'],
  ['vault', 'Vault'],
  ['packet_events', 'PacketEvents'],
  ['protocol_lib', 'ProtocolLib'],
  ['configurate', 'Configurate'],
  ['hikari_cp', 'HikariCP'],
  ['slf4j', 'SLF4J'],
];

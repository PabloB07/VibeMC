# Hoja informativa: forks de Paper (Folia, Pufferfish, Purpur y Leaf)

[English](./platforms-forks.md) | [Español](./platforms-forks.es.md)

*Compilada el 2026-12-02. Cada afirmación incluye la URL de origen y la fecha
«verificada el 2026-12-02»; los datos no verificables se marcan como NO
VERIFICADOS.*

## 1. Folia

| Elemento | Valor |
|---|---|
| Repositorio / rama | https://github.com/PaperMC/Folia — «Fork of Paper which adds regionised multithreading to the dedicated server»; `ver/26.3.x`, GPL-3.0, último push 2026-11-29 |
| `gradle.properties` | `group=dev.folia`, `mcVersion=26.3`, `apiVersion=26.3`, `channel=STABLE`, `paperRef=98df9e025…` |
| Tooling / **Java** | `io.papermc.paperweight.patcher` `2.0.0-beta.24`; **Java 25** (`JavaLanguageVersion.of(25)`, `options.release = 25`) |

Fuentes: https://api.github.com/repos/PaperMC/Folia , `gradle.properties`
y `build.gradle.kts` de la rama `ver/26.3.x` (verificados el 2026-12-02).

### 1.1 ¿Folia reutiliza `paper-api`? — **Sí**, hay tres evidencias

1. **Su build aplica parches al árbol `paper-api` de Paper.** El patcher
   `paperweight` reescribe el módulo API: `patchDir("paperApi") { upstreamPath =
   "paper-api"; patchesDir = file("folia-api/paper-patches"); outputDir =
   file("paper-api") }`. Fuente: `build.gradle.kts` de Folia (verificado el
   2026-12-02).
2. **`folia-api` se publica en el mismo repositorio público que `paper-api`:**
   `https://repo.papermc.io/repository/maven-public/`; `dev.folia:folia-api`;
   `<release>`/`<latest>` actuales = **`26.3.build.30-stable`**; versiones desde
   `1.19.4-R0.1-SNAPSHOT` hasta `1.21.11-R0.1-SNAPSHOT`, luego
   `26.1.2.build.8-stable` … `26.3.build.30-stable`. Fuente:
   https://repo.papermc.io/repository/maven-public/dev/folia/folia-api/maven-metadata.xml
   (verificado el 2026-12-02).
3. **La API regional está dentro de `paper-api`.** El Javadoc de
   `paper-api 26.3.build.258-stable` enumera `io.papermc.paper.threadedregions`
   —«API related to the regionized threading model used by Folia»— y
   `io.papermc.paper.threadedregions.scheduler`; la guía de Folia de Paper
   enlaza `RegionScheduler` al Javadoc de *Paper*. El README de Folia declara
   la dependencia con el repo
   `https://repo.papermc.io/repository/maven-public/`,
   `dev.folia:folia-api:[26.3.build,)` y `<scope>provided</scope>`.

Fuentes: https://jd.papermc.io/paper/ y README de Folia (verificados el
2026-12-02).

### 1.2 Modelo de hilos regional

Folia «agrupa chunks cargados cercanos para formar una “región independiente”…
cada región tiene su propio bucle de ticks… ejecutado en paralelo en un pool de
hilos. Ya no hay un hilo principal». Fuente: README de Folia (verificado el
2026-12-02).

- **Reglas de independencia:** una región que procesa ticks no puede crecer;
  posee un búfer de chunks fuera de su perímetro, no empieza a procesar si un
  vecino está procesando y las regiones adyacentes terminan fusionándose. Así,
  «una región activa garantiza que solo el hilo actual tenga acceso de escritura
  a los datos que contiene».
- **Ticks por región:** «Current Tick» es local a cada región; Game Time se
  divide en *Redstone Time* (por región) y *Global Game Time* más la luz diurna
  (región global, una tarea siempre activa a 20 TPS que controla «game rules,
  global game time, daylight time, console command handling, world border,
  weather»).
- **Utilidades entre regiones (NMS):** `EntityScheduler`, `RegionizedTaskQueue`,
  la cola de tareas de la región global y `RegionizedData`; la API ofrece
  equivalentes, pero «no tiene un proveedor de datos local a la región».
  Comandos de entidad/jugador se ejecutan en su región propietaria; los de
  consola, en la región global; el modificador de eventos asíncronos está
  obsoleto.

Fuente: https://docs.papermc.io/folia/reference/overview (verificada el
2026-12-02).

### 1.3 Superficie de la API de schedulers (todo dentro de `paper-api`)

| API | Acceso | Contrato documentado |
|---|---|---|
| `RegionScheduler` | `server.getRegionScheduler()` | Ejecuta por ubicación en la región que la posee; **no debe usarse para programar tareas de entidades** |
| `GlobalRegionScheduler` | `server.getGlobalRegionScheduler()` | Ejecuta tareas en la región global |
| `EntityScheduler` | `entity.getScheduler()` | Devuelve el scheduler de la entidad y la sigue entre regiones |
| `AsyncScheduler` | `server.getAsyncScheduler()` | Tareas independientes de los ticks; `Bukkit#isOwnedByCurrentRegion` permite comprobar si la región activa posee posiciones o entidades |

Fuentes: `jd.papermc.io/paper/io/papermc/paper/threadedregions/scheduler/RegionScheduler.html`,
`.../GlobalRegionScheduler.html` y
`jd.papermc.io/paper/org/bukkit/entity/Entity.html` (verificadas el 2026-12-02).

**Sobre `RegionizedServer`:** no hay una clase pública con ese nombre;
`jd.papermc.io/paper/io/papermc/paper/threadedregions/RegionizedServer.html`
y el equivalente de Folia devolvieron **HTTP 404**. El concepto (regiones y una
región global) sí está documentado; el nombre del tipo como API pública **NO
ESTÁ VERIFICADO**.

### 1.4 Por qué no se debe asumir `BukkitScheduler` / `runTask`

El README de Folia afirma: «Ya no hay hilo principal. Espero que **todos** los
plugins existentes necesiten *algún* nivel de modificación para funcionar en
Folia» y «partan de cero expectativas de compatibilidad». También: «las
regiones procesan ticks en paralelo, no de forma concurrente. No comparten
datos, no esperan compartir datos y compartirlos **causará corrupción de
datos**». Folia impide cargar plugins que no declaran `folia-supported: true`.

Fuente: README de Folia (verificado el 2026-12-02).

Paper confirma la opción segura: «si se usan estos schedulers en Paper, se
gestionan internamente para ofrecer la misma funcionalidad que en Folia». El
changelog de Paper 26.3 lo reafirma: la build 26.3-187 elimina el consejo de no
usar entity scheduler cuando no se apunta a Folia.

Fuentes: https://docs.papermc.io/paper/dev/folia-support/ y
`fill.papermc.io/v3/projects/paper/versions/26.3/builds?channel=STABLE`
(verificadas el 2026-12-02).

### 1.5 Patrones de adaptación recomendados

1. No usar `BukkitScheduler#runTask*` para modificar el mundo o entidades:
   usar `RegionScheduler#execute(plugin, location, …)` / `run(plugin, world,
   chunkX, chunkZ, …)` y `entity.getScheduler()` para operaciones de entidades,
   incluidos los teletransportes.
2. Usar `GlobalRegionScheduler` para reglas de juego, luz diurna, clima y
   `Server#dispatchCommand(Bukkit.getConsoleSender(), …)`; mover el trabajo
   bloqueante a `AsyncScheduler` y regresar a la región propietaria antes de
   tocar el estado del mundo.
3. Detectar la plataforma con
   `ServerBuildInfo.buildInfo().isBrandCompatible(Key.key("papermc", "folia"))`
   y declarar `folia-supported: true` en `plugin.yml` / `paper-plugin.yml`; de
   lo contrario, Folia no cargará el plugin.
4. Sustituir `Entity#teleport` por `Entity#teleportAsync`; el README de Folia
   dice: «This will NEVER UNDER ANY CIRCUMSTANCE come back».
5. Tratar los datos propios del plugin como compartidos; una colección
   concurrente mal utilizada puede ocultar problemas de hilos. Evitar APIs
   conocidas por fallar: gran parte de portales/respawn/login, **toda la API de
   scoreboard** y carga/descarga de mundos.

## 2. Pufferfish

| Elemento | Valor |
|---|---|
| Repositorio / rama | https://github.com/pufferfish-gg/Pufferfish — «A high-performance fork of Paper designed for large servers»; rama `ver/1.21`, último push 2025-12-21 |
| Módulos / coordenadas | `pufferfish-api`, `pufferfish-server`; `group=gg.pufferfish.pufferfish`, `version=1.21.10-R0.1-SNAPSHOT` |
| Tooling / Java | `paperweight.patcher` `2.0.0-beta.19`; **Java 21** (`options.release.set(21)`) |
| **Artefacto API público** | **No se encontró** |

Fuentes: https://api.github.com/repos/pufferfish-gg/Pufferfish y los archivos
`gradle.properties` / `build.gradle.kts` de `ver/1.21` (verificados el
2026-12-02).

**¿Consume el mismo `paper-api`? Sí.** Usa el mismo patrón de patcher que Folia:
`patchDir("paperApi") { upstreamPath = "paper-api"; patchesDir =
file("pufferfish-api/paper-patches"); outputDir = file("paper-api") }`, además
de `maven("https://repo.papermc.io/repository/maven-public/")` en cada
subproyecto y `paperRef=2f7f139762…`.

Compatibilidad de Paper API, frase textual de la lista de funciones del README:
«Complete compatibility with any plugin compatible with Paper».
Fuentes: `build.gradle.kts`, `gradle.properties` y README de Pufferfish
(`ver/1.21`), verificados el 2026-12-02.

**No publica coordenadas.** El README documenta `./gradlew publishToMavenLocal`;
el `build.gradle.kts` raíz aplica `maven-publish`, pero no configura repositorio
de publicación. La URL
`https://repo.papermc.io/repository/maven-public/gg/pufferfish/pufferfish/pufferfish-api/maven-metadata.xml`
devuelve **HTTP 404**. **Consecuencia para VibeMC: apuntar a
`io.papermc.paper:paper-api`.**

## 3. Purpur

| Elemento | Valor |
|---|---|
| Repositorio / rama | https://github.com/PurpurMC/Purpur — «drop-in replacement for Paper servers designed for configurability, and new fun and exciting gameplay features»; `ver/26.3`, último push 2026-11-28, MIT |
| Módulos / coordenadas | `purpur-api`, `purpur-server`, `purpur-checkstyle`, `test-plugin`; `org.purpurmc.purpur:purpur-api` en `https://repo.purpurmc.org/snapshots` |
| Rango de versiones | `[26.2.build,)` (Maven) / `26.2.build.+` (Gradle), `<scope>provided</scope>`; `<release>`/`<latest>` actuales = **`26.3.build.2661-stable`** |

Fuentes: https://api.github.com/repos/PurpurMC/Purpur ,
https://raw.githubusercontent.com/PurpurMC/Purpur/ver/26.3/README.md y
https://repo.purpurmc.org/snapshots/org/purpurmc/purpur/purpur-api/maven-metadata.xml
(verificadas el 2026-12-02).

**`purpur-api` frente a `paper-api`:** la frase de evidencia, impresa tras los
fragmentos de dependencias del README, dice: «Yes, this also includes all API
provided by Paper, Spigot, and Bukkit». JavaDocs:
https://purpurmc.org/javadoc. Fuente: README de Purpur (verificado el
2026-12-02).

**Configuración.** Purpur se diferencia por su configurabilidad y funciones
nuevas de gameplay; compila `purpur-api` y `purpur-server` por separado (el
artefacto listo para servidor se obtiene con `./gradlew createPaperclipJar`) y
documenta una API de descargas en `https://api.purpurmc.org/v2/purpur`. La lista
exacta de archivos/claves propios de configuración de Purpur **NO ESTÁ
VERIFICADA**. Fuente: README de Purpur (verificado el 2026-12-02).

## 4. Leaf

| Elemento | Valor |
|---|---|
| Repositorio / rama | https://github.com/Winds-Studio/Leaf — «A Paper fork focused on finding the balance between performance, vanilla mechanics, and stability»; `ver/26.3`, último push 2026-11-28 |
| Coordenadas de API / Java | `cn.dreeam.leaf:leaf-api` en `https://maven.leafmc.one/snapshots/`; versión `26.3.local-SNAPSHOT` (`<latest>` actual; `<release>` = `26.2.build.683-alpha`); **Java 25** |

Fuentes: https://api.github.com/repos/Winds-Studio/Leaf ,
https://raw.githubusercontent.com/Winds-Studio/Leaf/ver/26.3/README.md y
https://maven.leafmc.one/snapshots/cn/dreeam/leaf/leaf-api/maven-metadata.xml
(verificadas el 2026-12-02).

**Compatibilidad con Paper API**, frases textuales del README: «**Based on
Paper** for generic performance and flexible API»; «**Fully compatible** with
Spigot and Paper plugins»; «More customized relying on features of
**Purpur**» (los créditos enumeran parches de Gale, Pufferfish y Purpur).

**¿Fork ligero?** Leaf se describe como «a Paper fork»; no está **VERIFICADO**
en fuentes oficiales si la comunidad lo clasifica como fork ligero o conjunto
de parches extenso. La licencia es «various open source licenses from its
upstream projects» (LICENSE.md).

## 5. Resumen: ¿usan el mismo artefacto `paper-api`?

| Fork | Artefacto API público | Coordenadas | ¿Reutiliza `paper-api`? | Evidencia |
|---|---|---|---|---|
| **Folia** | Sí | `dev.folia:folia-api` en repo.papermc.io | **Sí** | `patchDir("paperApi") { upstreamPath = "paper-api" … outputDir = file("paper-api") }` |
| **Pufferfish** | No (solo local) | `gg.pufferfish.pufferfish:pufferfish-api` — 404 en el repo de Paper | **Sí** | mismo patrón `patchDir` y «Complete compatibility with any plugin compatible with Paper» |
| **Purpur** | Sí | `org.purpurmc.purpur:purpur-api` en repo.purpurmc.org | **Sí** | «Yes, this also includes all API provided by Paper, Spigot, and Bukkit.» |
| **Leaf** | Sí | `cn.dreeam.leaf:leaf-api` en maven.leafmc.one | **Sí** | «Based on Paper for generic performance and flexible API» + «Fully compatible with Spigot and Paper plugins» |

**Conclusión para un generador de plugins:** los cuatro forks descienden de
Paper y ofrecen una API superset de Paper, por lo que compilar contra
`io.papermc.paper:paper-api` produce un JAR que carga en Paper, Folia,
Pufferfish, Purpur y Leaf, con dos salvedades: **Folia requiere además código
seguro para hilos regionales y `folia-supported: true`**, y Pufferfish no
publica su propio artefacto de API.

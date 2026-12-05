# Ficha técnica: plataformas de plugins Paper / Spigot

[English](./platforms-paper-spigot.md) | [Español](./platforms-paper-spigot.es.md)

*Compilada el 2026-12-02. Cada afirmación incluye la URL oficial de origen y
la fecha de acceso «verificado el 2026-12-02». Lo que no se pudo leer
directamente en una página oficial se marca como NO VERIFICADO.*

## 1. PaperMC: versiones, repositorio, coordenadas y JavaDocs

### 1.1 Versiones de Minecraft compatibles con Paper

Fuente: API PaperMC «fill» v3, proyecto `paper` —
https://fill.papermc.io/v3/projects/paper (verificada el 2026-12-02).

| Familia de versiones | Versiones de Minecraft disponibles |
|---|---|
| 26.x (esquema nuevo) | 26.3 (26.3, 26.3-rc-3), 26.2 (26.2, 26.2-rc-2), 26.1 (26.1.2, 26.1.1) |
| 1.21 | 1.21.11 (rc3, rc2, rc1, pre5–pre3), 1.21.10, 1.21.9 (+rc1/pre4–pre2), 1.21.8, 1.21.7, 1.21.6, 1.21.5, 1.21.4, 1.21.3, 1.21.1, 1.21 |
| 1.20 | 1.20.6, 1.20.5, 1.20.4, 1.20.2, 1.20.1, 1.20 |
| 1.19–1.12 | 1.19.4, 1.19.3, 1.19.2, 1.19.1, 1.19 / 1.18.2, 1.18.1, 1.18 / 1.17.1, 1.17 / 1.16.5, 1.16.4, 1.16.3, 1.16.2, 1.16.1 / 1.15.2, 1.15.1, 1.15 / 1.14.4–1.14 / 1.13.2, 1.13.1, 1.13, 1.13-pre7 / 1.12.2, 1.12.1, 1.12 |
| Legacy | 1.11.2, 1.10.2, 1.9.4, 1.8.8, 1.7.10 |

**Última build estable de Paper (al 2026-12-02): Paper 26.3, build 273** —
`paper-26.3-273.jar`, publicada el 2026-12-01. Evidencia en la API fill v3,
`?channel=STABLE`, primera entrada: `{"id":273,"time":"2026-12-01T09:41:35Z",
"channel":"STABLE", ... "name":"paper-26.3-273.jar"}`.

Fuente: https://fill.papermc.io/v3/projects/paper/versions/26.3/builds?channel=STABLE
(verificada el 2026-12-02).

**Cambio importante en el formato de versión.** La documentación de Paper dice:
«Antes de `26.1` (`1.21.11` e inferiores), el formato era
`{VERSION}-R0.1-SNAPSHOT`, sin forma de especificar una build concreta». Desde
26.1 se usa `{VERSION}.build.N-{stable|alpha|beta}`.

Fuente: https://docs.papermc.io/paper/dev/project-setup/ (verificada el
2026-12-02).

### 1.2 Repositorio Maven oficial

| Elemento | Valor |
|---|---|
| URL del repositorio | `https://repo.papermc.io/repository/maven-public/` |
| ID del repositorio en Gradle | `papermc` (el ejemplo de la documentación asigna `name = "papermc"`) |

Fuentes: https://docs.papermc.io/paper/dev/project-setup/ y
https://docs.papermc.io/paper/dev/userdev/ (verificadas el 2026-12-02).

### 1.3 Coordenadas de Paper API

- Grupo/artefacto: `io.papermc.paper:paper-api`; el fragmento oficial usa
  `compileOnly("io.papermc.paper:paper-api:26.3.build.+")` (hay una pestaña
  Maven, pero está marcada como «Maven (Discouraged)»).
- Fuente: https://docs.papermc.io/paper/dev/project-setup/ (verificada el
  2026-12-02).

Versiones publicadas, leídas del archivo de metadatos actual:
https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml
(verificado el 2026-12-02).

| Tipo | Valor encontrado en `maven-metadata.xml` |
|---|---|
| `<release>` / `<latest>` | `26.3-pre-2.build.0-alpha` |
| Mayor versión publicada `-stable` | `26.3.build.271-stable` |
| Canales de builds 26.3 en el archivo | `-alpha` 26.3.build.3–173, `-beta` 26.3.build.134–174, `-stable` 26.3.build.175–271 |
| Versiones con formato antiguo aún presentes | `1.21.11-R0.1-SNAPSHOT` … `1.17-R0.1-SNAPSHOT` (además de `1.21.5-no-moonrise-SNAPSHOT`) |
| `lastUpdated` | `20261201094423` |

Una dependencia actual sería `io.papermc.paper:paper-api:26.3.build.+` o la
versión fija `io.papermc.paper:paper-api:26.3.build.271-stable`.

### 1.4 JavaDocs

- JavaDocs de Paper API: **https://jd.papermc.io/paper** — la página muestra
  «paper-api 26.3.build.258-stable API», descrita como «Bukkit, the plugin
  development framework» (verificado el 2026-12-02).
- JavaDocs de Folia API: **https://jd.papermc.io/folia** (enlazados desde la
  cabecera de todas las páginas de documentación; verificado el 2026-12-02).
- Paquetes destacados: `org.bukkit.*`, `org.spigotmc.*`,
  `io.papermc.paper.plugin.bootstrap`,
  `io.papermc.paper.plugin.loader`,
  `io.papermc.paper.plugin.lifecycle.event.*`,
  `io.papermc.paper.threadedregions.scheduler` (schedulers de Folia dentro de
  paper-api; verificado el 2026-12-02).

## 2. Descriptor del plugin: `plugin.yml` y `paper-plugin.yml`

### 2.1 Disponibilidad de `paper-plugin.yml`

La documentación de Paper conserva una copia archivada de la guía «Paper
Plugins» en **`/paper/1.19/...`**, actualizada por última vez el 2023-06-11,
que describe `paper-plugin.yml` con las claves `bootstrapper:` y `loader:`.
Esto demuestra que el formato existe **desde la documentación de la línea
1.19** (la primera build exacta es NO VERIFICADA solo con estas páginas). La
documentación actual aún lo llama experimental: «This is experimental and may
be subject to change».

Fuentes: https://docs.papermc.io/paper/1.19/dev/getting-started/paper-plugins
y https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ (verificadas
el 2026-12-02).

### 2.2 Comparación

| Aspecto | `plugin.yml` (formato Bukkit) | `paper-plugin.yml` (formato Paper) |
|---|---|---|
| Se ejecuta en Spigot | Sí | No; solo el cargador de Paper |
| Comandos | Se declaran en YAML dentro de `commands:` | **No compatible**; se registran con Brigadier Command API |
| Orden de dependencias | Listas planas `depend` / `softdepend` / `loadbefore` | Mapa estructurado `dependencies.bootstrap` + `dependencies.server` |
| Bootstrapper / loader | Solo clave `paper-plugin-loader:` | Claves `bootstrapper:` + `loader:` |
| Carga de clases | Modelo compartido heredado | Aislada salvo que `join-classpath: true` |
| Supuesto de mappings | Mappings de Spigot salvo que el manifiesto indique otra cosa | Mappings de Mojang |

Fuentes: https://docs.papermc.io/paper/dev/plugin-yml/ y
https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ (verificadas
el 2026-12-02).

### 2.3 Claves de `plugin.yml` (referencia de Paper)

Obligatorias: `name`, `version`, `main`.

Opcionales: `description`, `author` / `authors`, `contributors`, `website`,
`api-version`, `load` (`STARTUP`|`POSTWORLD`, por defecto `POSTWORLD`),
`prefix`, `libraries`, `permissions`, `default-permission`, `commands`,
`depend`, `softdepend`, `loadbefore`, `provides`, además de las específicas de
Paper `paper-plugin-loader` y `paper-skip-libraries`.

Semántica clave: `api-version` acepta **1.13–26.3** y, si se omite, el plugin
carga como plugin heredado y muestra un aviso en consola; la ausencia de un
plugin `depend` impide cargar, mientras `softdepend` solo afecta la
funcionalidad.

Fuente: https://docs.papermc.io/paper/dev/plugin-yml/ (verificada el
2026-12-02).

### 2.4 API de bootstrap

`io.papermc.paper.plugin.bootstrap.PluginBootstrap` declara dos métodos:
`bootstrap(BootstrapContext)` y `createPlugin(PluginProviderContext)`, que
permite pasar argumentos al constructor de `JavaPlugin`. La documentación
indica que bootstrapper se ejecuta «antes de crear la instancia
`MinecraftServer`» y que muchas llamadas a la API de Bukkit pueden devolver
null o lanzar una excepción en esa fase.

Interfaces complementarias: `io.papermc.paper.plugin.loader.PluginLoader`
(construcción del classpath; `JarLibrary`, `MavenLibraryResolver`) y
`io.papermc.paper.plugin.lifecycle.event.LifecycleEventManager`.

Fuentes: https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ y
https://docs.papermc.io/paper/dev/lifecycle (verificadas el 2026-12-02).

### 2.5 `LifecycleEvents` y declaración de dependencias

`io.papermc.paper.plugin.lifecycle.event.types.LifecycleEvents` se usa con
`LifecycleEventManager<Plugin>` (`Plugin#getLifecycleManager()`) o
`LifecycleEventManager<BootstrapContext>` (`BootstrapContext#getLifecycleManager()`).
Los handlers se crean con `LifecycleEvents.SOME_EVENT.newHandler(...)`, se
pueden configurar con `.priority(n)` / `.monitor()` y se registran con
`registerEventHandler(config)`.

Fuente: https://docs.papermc.io/paper/dev/lifecycle (verificada el 2026-12-02).

Sintaxis de dependencias y orden de carga para `paper-plugin.yml` (estructura
textual de la documentación):

```yaml
dependencies:
  bootstrap:
    RegistryPlugin:
      load: BEFORE        # BEFORE | AFTER | OMIT (por defecto OMIT)
      required: true      # por defecto true
      join-classpath: true # por defecto true
  server:
    RequiredPlugin:
      load: AFTER
      required: true
      join-classpath: false
```

- `load` indica «si este plugin debe cargarse antes o después de **tu** plugin»;
  `OMIT` deja el orden sin definir.
- Los plugins de Paper no usan el campo `dependencies` para el orden de carga:
  Paper ignora para ese propósito las listas Bukkit `depend` / `softdepend`.
- Los ciclos **no** se resuelven automáticamente: el servidor registra
  `Circular plugin loading detected` y se niega a iniciar.
- Para destinos Folia también se requiere `folia-supported: true`, en cualquiera
  de los dos descriptores.

Fuentes: https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ y
https://docs.papermc.io/paper/dev/folia-support/ (verificadas el 2026-12-02).

## 3. paperweight-userdev

| Elemento | Valor |
|---|---|
| ID del plugin Gradle | `io.papermc.paperweight.userdev` |
| Versión actual (documentación) | `2.0.0-beta.24` |
| Confirmación de versión | Los metadatos del Plugin Portal enumeran `2.0.0-beta.24` como `<latest>` / `<release>` |
| Copia en Maven de Paper | https://repo.papermc.io/repository/maven-public/io/papermc/paperweight/paperweight-userdev/maven-metadata.xml muestra solo SNAPSHOT (`<release>1.5.0`, `<latest>2.0.0-SNAPSHOT`) |

Fuentes: https://docs.papermc.io/paper/dev/userdev/ y
https://plugins.gradle.org/m2/io/papermc/paperweight/paperweight-userdev/maven-metadata.xml
(verificadas el 2026-12-02).

Qué ofrece:

- Una dependencia a un **dev bundle**, declarada como
  `paperweight.paperDevBundle("26.3.build.+")`. La documentación dice: «debes
  eliminar cualquier dependencia de Paper API, ya que el dev bundle la incluye».
- Acceso a internals del servidor durante el desarrollo; es «la única forma
  compatible de acceder a internals del servidor, ya que redistribuir el JAR
  del servidor va contra el Minecraft EULA».
- Artefactos de desarrollo con mappings de Mojang: el JAR `-dev` de
  `build/libs` usa mappings Mojang y «no funcionará en servidores que no sean
  Paper»; `reobfJar` genera el JAR runtime con mappings de Spigot.
- **La reobfuscación se elimina para 26.1 y posteriores:** «desde Minecraft
  26.1, Paper ya no admite plugins ofuscados porque Mojang eliminó la
  ofuscación de su JAR de servidor… la función de reobfuscación ya no funciona
  con dev bundles 26.1+».
- Los mappings se pueden elegir mediante
  `paperweight.reobfArtifactConfiguration = ...ReobfArtifactConfiguration.MOJANG_PRODUCTION`
  (o `REOBF_PRODUCTION`).

Los repositorios `pluginManagement` deben incluir `gradlePluginPortal()` y
`maven("https://repo.papermc.io/repository/maven-public/")`, ya que las
versiones prerelease de paperweight-userdev solo están en el Maven de Paper.

Fuente: https://docs.papermc.io/paper/dev/userdev/ (verificada el 2026-12-02).

## 4. Sombreado y relocación: com.gradleup.shadow (Kotlin DSL)

Verificado el 2026-12-02 con Maven Central (las rutas solicitadas
`plugins.gradle.org/m2/...` responden 404; el plugin se publica en Maven Central
y se resuelve desde Gradle Plugin Portal):

- Marcador:
  https://repo.maven.apache.org/maven2/com/gradleup/shadow/com.gradleup.shadow.gradle.plugin/maven-metadata.xml
  → `<latest>9.6.1</latest>`, `<release>9.6.1</release>`.
- Artefacto de implementación `com.gradleup.shadow:shadow-gradle-plugin`:
  https://repo.maven.apache.org/maven2/com/gradleup/shadow/shadow-gradle-plugin/maven-metadata.xml
  → versión 9.6.1.

**Nota importante de migración:** las coordenadas heredadas
`com.github.johnrengelman:shadow` **ya no se pueden resolver desde Maven
Central** (la ruta devuelve HTTP 404 y search.maven.org encuentra cero
resultados para ese grupo; verificado el 2026-12-02). Usa
`id("com.gradleup.shadow") version "9.6.1"`.

Ejemplo de relocación (Kotlin DSL):

```kotlin
plugins {
    id("com.gradleup.shadow") version "9.6.1"
}

tasks.named<ShadowJar>("shadowJar") {   // o: tasks.shadowJar { ... }
    archiveClassifier.set("")
    minimize()
    relocate("com.zaxxer.hikari", "com.vibemc.libs.hikari")
    relocate("org.postgresql", "com.vibemc.libs.postgresql")
}
```

Cuando se aplica paperweight-userdev, la salida de shadow se convierte
automáticamente en entrada de `reobfJar` (según la documentación de Paper);
mantén `tasks.assemble { dependsOn(tasks.reobfJar) }`.

## 5. Alternativa Maven (sin Gradle)

Verificado el 2026-12-02 con archivos `maven-metadata.xml` de Maven Central:

- `org.apache.maven.plugins:maven-compiler-plugin` → `<release>4.0.0-beta-5</latest>`
  (última actualización 2026-09-02); la última versión GA 3.x es 3.15.0.
  URL: https://repo1.maven.org/maven2/org/apache/maven/plugins/maven-compiler-plugin/maven-metadata.xml
- `org.apache.maven.plugins:maven-shade-plugin` → versión 3.6.2
  (actualizada el 2026-03-05). URL:
  https://repo1.maven.org/maven2/org/apache/maven/plugins/maven-shade-plugin/maven-metadata.xml
- Paper API (repo PaperMC): última estable `26.3.build.273-stable`;
  `26.3-pre-2.build.0-alpha` figura como `<latest>` (actualizada el
  2026-12-01). URL:
  https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml
- Spigot API **no está en Maven Central** (404); se publica en Nexus de
  SpigotMC: https://hub.spigotmc.org/nexus/content/repositories/public/org/spigotmc/spigot-api/maven-metadata.xml
  → última `26.3-R0.1-SNAPSHOT` (actualizada el 2026-11-23).

```xml
<repositories>
  <repository><id>papermc</id><url>https://repo.papermc.io/repository/maven-public/</url></repository>
</repositories>

<properties>
  <maven.compiler.release>21</maven.compiler.release> <!-- 25 para destinos MC 26.1+ -->
</properties>

<dependencies>
  <dependency>
    <groupId>io.papermc.paper</groupId><artifactId>paper-api</artifactId>
    <version>26.3.build.273-stable</version><scope>provided</scope>
  </dependency>
  <dependency>
    <groupId>com.zaxxer</groupId><artifactId>HikariCP</artifactId><version>7.1.0</version>
  </dependency>
  <dependency>
    <groupId>org.projectlombok</groupId><artifactId>lombok</artifactId><version>1.18.48</version><scope>provided</scope>
  </dependency>
</dependencies>

<build><plugins>
  <plugin>
    <groupId>org.apache.maven.plugins</groupId><artifactId>maven-compiler-plugin</artifactId>
    <version>4.0.0-beta-5</version>
    <configuration>
      <release>${maven.compiler.release}</release>
      <annotationProcessorPaths>
        <path><groupId>org.projectlombok</groupId><artifactId>lombok</artifactId><version>1.18.48</version></path>
      </annotationProcessorPaths>
    </configuration>
  </plugin>
  <plugin>
    <groupId>org.apache.maven.plugins</groupId><artifactId>maven-shade-plugin</artifactId>
    <version>3.6.2</version>
    <executions><execution><phase>package</phase><goals><goal>shade</goal></goals>
      <configuration>
        <relocations>
          <relocation><pattern>com.zaxxer.hikari</pattern><shadedPattern>com.vibemc.libs.hikari</shadedPattern></relocation>
        </relocations>
      </configuration>
    </execution></executions>
  </plugin>
</plugins></build>
```

**Compatibilidad con JDK:** si se compila con JDK 25, usar
maven-compiler-plugin **4.0.0-beta-5**; no está verificado si la versión 3.15.0
es compatible con JDK 25. Maven tampoco tiene una abstracción de toolchain
como Gradle: la JVM de Maven es la JVM del compilador (o se puede usar
`maven.compiler.executable` / `--release`).

## 6. Lombok (Kotlin DSL) y compatibilidad con JDK 25

Changelog (https://projectlombok.org/changelog, verificado el 2026-12-02):
la última versión es **v1.18.48 (1 de septiembre de 2026)** —«PLATFORM: JDK27
support added». Historial relevante:

- **1.18.40 (4 sep. 2025):** soporte para JDK 25 (#3859).
- 1.18.44 (mar. 2026): corrección de JDK 25 para `val` / `@ExtensionMethod`.
- 1.18.46 (abr. 2026): soporte para JDK 26.
- 1.18.48 (sep. 2026): soporte para JDK 27; `@SuperBuilder` pasa al paquete
  principal.

Por tanto, **Java 25 es compatible desde Lombok 1.18.40**; usar 1.18.48 o
posterior (coincide con `<release>1.18.48</lastUpdated>` de Central).
Configuración Kotlin DSL (plugin Java):

```kotlin
plugins { id("com.gradleup.shadow") version "9.6.1" }

dependencies {
    compileOnly("org.projectlombok:lombok:1.18.48")
    annotationProcessor("org.projectlombok:lombok:1.18.48")
    // no incluir lombok en el JAR; solo se usa como procesador de compilación
}

tasks.withType<JavaCompile> {
    options.release.set(21) // o 25
}
```

## 7. Versiones de bibliotecas clave

Versiones `<release>` de `maven-metadata.xml` de Maven Central, obtenidas el
2026-12-02:

| Biblioteca | Última versión `<release>` | Actualizada | URL de metadatos |
|---|---|---|---|
| net.kyori:adventure-api | 5.2.0 | 2026-06-27 | https://repo1.maven.org/maven2/net/kyori/adventure-api/maven-metadata.xml |
| net.kyori:adventure-text-minimessage | 5.2.0 | 2026-06-27 | https://repo1.maven.org/maven2/net/kyori/adventure-text-minimessage/maven-metadata.xml |
| com.zaxxer:HikariCP | 7.1.0 | 2026-06-14 | https://repo1.maven.org/maven2/com/zaxxer/HikariCP/maven-metadata.xml |
| org.spongepowered:configurate-yaml | 4.2.0 | 2025-02-26 | https://repo1.maven.org/maven2/org/spongepowered/configurate-yaml/maven-metadata.xml |
| org.slf4j:slf4j-api | 2.1.0-alpha1 (**prerelease**; estable más reciente = **2.0.20**) | 2026-09-22 | https://repo1.maven.org/maven2/org/slf4j/slf4j-api/maven-metadata.xml |
| dev.jorel:commandapi | 12.0.0 | 2026-07-28 | https://repo1.maven.org/maven2/dev/jorel/commandapi/maven-metadata.xml |
| org.xerial:sqlite-jdbc | 3.54.1.0 | 2026-10-29 | https://repo1.maven.org/maven2/org/xerial/sqlite-jdbc/maven-metadata.xml |
| com.mysql:mysql-connector-j | 26.10.0 (nuevo esquema por fecha; última 9.x = 9.7.0) | 2026-10-20 | https://repo1.maven.org/maven2/com/mysql/mysql-connector-j/maven-metadata.xml |
| org.postgresql:postgresql | 42.7.15 | 2026-11-23 | https://repo1.maven.org/maven2/org/postgresql/postgresql/maven-metadata.xml |
| io.lettuce:lettuce-core | 8.0.0.BETA2 (**prerelease**; estable más reciente = **7.9.0.RELEASE**) | 2026-11-23 | https://repo1.maven.org/maven2/io/lettuce/lettuce-core/maven-metadata.xml |
| org.projectlombok:lombok | 1.18.48 | 2026-09-01 | https://repo1.maven.org/maven2/org/projectlombok/lombok/maven-metadata.xml |
| io.papermc.paper:paper-api | 26.3.build.273-stable (latest: 26.3-pre-2.build.0-alpha) | 2026-12-01 | https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml |

**No están en Maven Central (verificado el 2026-12-02); resolver con JitPack:**

| Biblioteca | Coordenadas / versión | Notas |
|---|---|---|
| com.github.MilkBowl:VaultAPI | **1.7.1**, repo `https://jitpack.io` | El grupo `com/github/MilkBowl/` devuelve 404 en Central; mvnrepository indica JitPack; último release de GitHub «VaultAPI 1.7.1» |
| com.github.retrooper:packetevents-spigot | **NO VERIFICADO en Central** | `com/github/retrooper/` devuelve 404 en Central (search.maven.org: cero resultados). Coordenadas actuales `io.github.retrooper.packetevents:packetevents-spigot:v2.13.0` en JitPack (6 ago. 2026, según la página del artefacto de mvnrepository) |

## 8. Aprovisionamiento automático de toolchains Java (foojay resolver)

La URL del brief (`https://plugins.gradle.org/m2/org/foojay/gradle/foojay-resolver-convention/maven-metadata.xml`)
devuelve **HTTP 404**: ese ID de plugin está obsoleto. El equipo de **Gradle**
mantiene el plugin con el ID
`org.gradle.toolchains.foojay-resolver-convention`:

- Metadatos del marcador (verificados el 2026-12-02):
  https://plugins.gradle.org/m2/org/gradle/toolchains/foojay-resolver-convention/org.gradle.toolchains.foojay-resolver-convention.gradle.plugin/maven-metadata.xml
  → `<latest>1.0.0</latest>`, `<release>1.0.0</release>`, última actualización
  2025-05-19 (versiones 0.1 → 1.0.0).
- Uso oficial: https://docs.gradle.org/current/userguide/toolchains.html
  (aplicado en `settings.gradle.kts`, versión 1.0.0).
- Repositorio: https://github.com/gradle/foojay-toolchains — requiere Gradle
  7.6 o posterior; las versiones 1.0.0+ requieren Java 17 o posterior.
- **Precaución con Gradle 9:** foojay-resolver-convention ≤ 0.5.0 falla en
  Gradle 9 (`NoSuchFieldError: JvmVendorSpec.IBM_SEMERU`); usar ≥ 1.0.0
  (issue conocido de React Native #1349). VibeMC usa Gradle 9.9.3; fijar
  **1.0.0**.

```kotlin
// settings.gradle.kts
plugins {
    id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}
```

**Origen de los JDK:** el plugin resuelve distribuciones mediante la API Disco
de foojay (`https://api.foojay.io/disco/v3.0`), cuyas redirecciones apuntan a
CDN de proveedores, por ejemplo `https://api.adoptium.net/v3/info/available_releases`.
Verificado en vivo el 2026-12-02: versiones LTS 8/11/17/21/25,
`most_recent_lts: 25`. Esto habilita el «Daemon JVM auto-provisioning» de
Gradle 8.13+ (`./gradlew updateDaemonJvm` escribe entradas `toolchainUrl.*`).

**Limitaciones sin conexión / con proxy corporativo:**

- El aprovisionamiento descarga JDK **durante la compilación**. En una red CI
  restringida fallará salvo que los ajustes del proxy
  (`systemProp.https.proxyHost` / `Port`, `org.gradle.jvmargs`) permitan
  `api.fojay.io` (Adoptium, etc.) o se configure un mirror/proxy.
- Las compilaciones aisladas o sin conexión deben preinstalar los JDK y dejar
  que la detección automática los encuentre localmente; sin repositorios de
  toolchains, Gradle 9 muestra la obsolescencia «no-toolchain-repositories».
- Las descargas de toolchains Java son propias de cada máquina; para agentes
  de build conviene incluir JDK 21/25 en la imagen en vez de depender del
  resolver.
- Configurar `toolchainUrl.LINUX.X86_64` para usar un servidor interno si los
  hosts directos de descarga están bloqueados.

## 9. Base recomendada de VibeMC (resumen)

- **Gradle:** wrapper 9.9.3, Kotlin DSL, `foojay-resolver-convention 1.0.0`
  en `settings.gradle.kts`, `java.toolchain.languageVersion = 21` explícito
  (25 para builds solo para 26.x).
- **Paper/Folia:** paperweight-userdev 2.0.0-beta.24 con
  `paperweight.paperDevBundle("26.3.build.+")`; Folia requiere
  `folia-supported: true` y admite solo su propio subconjunto de API.
- **Sombreado:** com.gradleup.shadow 9.6.1 (no usar las coordenadas antiguas de
  johnrengelman).
- **Bibliotecas:** HikariCP 7.1.0, Adventure 5.2.0, CommandAPI 12.0.0,
  sqlite-jdbc 3.54.1.0, postgresql 42.7.15, lettuce-core 7.9.0.RELEASE
  (8.0.0.BETA2 sigue en beta), slf4j-api 2.0.20 (2.1.0-alpha1 es prerelease),
  VaultAPI 1.7.1 + PacketEvents v2.13.0 mediante JitPack.
- **Alternativa Maven:** maven-compiler-plugin 4.0.0-beta-5 +
  maven-shade-plugin 3.6.2, `paper-api 26.3.build.273-stable` desde el
  repositorio de PaperMC.

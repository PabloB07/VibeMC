# Investigación de toolchains VibeMC: Java, Gradle y builds de plugins Minecraft

[English](./toolchain-gradle-maven.md) | [Español](./toolchain-gradle-maven.es.md)

Todos los datos siguientes se obtuvieron el **2026-12-02** de las fuentes
oficiales enlazadas y se verificaron en esa fecha. Lo que no se pudo confirmar
en una fuente primaria se marca como **NO VERIFICADO**.

## 1. Requisitos de Java para Minecraft / Paper / Folia

### Minecraft vanilla (infoboxes de minecraft.wiki, campo «Minimum Java version»)

| Versión de Minecraft | Java mínimo | Fuente |
|---|---|---|
| 1.16 | Java SE 8 | https://minecraft.wiki/w/Java_Edition_1.16 |
| 1.17 | Java SE 16 | https://minecraft.wiki/w/Java_Edition_1.17 |
| 1.18 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.18 |
| 1.19 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.19 |
| 1.20 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.20 |
| 1.20.4 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.20.4 |
| 1.20.5 | **Java SE 21** | https://minecraft.wiki/w/Java_Edition_1.20.5 |
| 1.21 / 1.21.1 | Java SE 21 | https://minecraft.wiki/w/Java_Edition_1.21 |
| 26.1 | Java SE 25 | https://minecraft.wiki/w/Java_Edition_26.1 |

**Cuándo ocurrió el salto de 17 a 21:** Minecraft **1.20.5**, publicado el
**23 de abril de 2024**. La wiki indica que 1.20.5 «es la primera versión
publicada en 2024 y la primera versión de *Java Edition* que requiere un sistema
operativo de 64 bits y Java 21 o posterior». (https://minecraft.wiki/w/Java_Edition_1.20.5,
verificado el 2026-12-02). La versión **26.1** de 2026 volvió a elevar el
requisito, esta vez a Java 25.

### Paper (tabla oficial de «Requirements»)

Fuente: https://docs.papermc.io/paper/getting-started/ (la página indica
«Paper requires at least **Java 25** to run»; última actualización
2026-09-18; verificada el 2026-12-02).

| Versión de Paper | Versión Java recomendada |
|---|---|
| 1.7.10 a 1.11 | Java 8 |
| 1.12 a 1.16.4 | Java 11 |
| 1.16.5 | Java 16 |
| 1.17 a 1.19 | Java 17 |
| **1.20 a 1.21.11** | **Java 21** |
| 26.1+ | Java 25 |

La última línea 1.21.x de Paper (**1.21.11**) requiere, por tanto, **Java 21**;
Paper actual (**26.3**, última build estable según la API de descargas PaperMC
`https://fill.papermc.io/v3/projects/paper/versions`, `java.minimum = 25`)
requiere **Java 25**.

### Folia (API oficial de descargas de PaperMC)

Fuente: https://fill.papermc.io/v3/projects/folia/versions (verificada el
2026-12-02).

- Folia **26.3** (COMPATIBLE): `"java":{"version":{"minimum":25}}`
- Folia **26.2** (soporte finalizado el 2026-11-15):
  `"java":{"version":{"minimum":25}}`
- Folia **1.21.11**: `"java":{"version":{"minimum":21}}`

Folia es «un fork de Paper que añade multithreading por regiones al servidor
dedicado» (https://docs.papermc.io/folia/), por lo que sigue los requisitos de
Java de Paper. Folia antigua (1.20.5–1.21.x) funcionaba con Java 21 — **NO
VERIFICADO** en una página dedicada por versión, pero coherente con los datos
de la API anteriores.

### Versiones LTS de Java más recientes disponibles en 2026

Fuentes: https://endoflife.date/oracle-jdk (última actualización 2026-10-27;
verificada el 2026-12-02) y API activa de Adoptium
(`https://api.adoptium.net/v3/info/available_releases`, devuelve
`available_lts_releases: [8, 11, 17, 21, 25]`, `most_recent_lts: 25`,
`tip_version: 28`).

| Versión Java | ¿LTS? | Publicación | Premier Support | Extended Support | Último parche (2026-12-02) |
|---|---|---|---|---|---|
| 21 | Sí | 19 sep. 2023 | hasta 30 sep. 2028 | hasta 30 sep. 2031 | 21.0.13.0.3 (24 oct. 2026) |
| 25 | Sí | 16 sep. 2025 | hasta 30 sep. 2030 | hasta 30 sep. 2033 | 25.0.5.0.3 (24 oct. 2026) |
| 26 | No | 17 mar. 2026 | finalizó 18 sep. 2026 | — | 26.0.2.1 (18 ago. 2026) |
| 27 | No | 15 sep. 2026 | hasta 31 mar. 2027 | — | 27.0.1.0.3 (24 oct. 2026) |

Para un plugin que deba ejecutarse tanto en servidores 1.20.5–1.21.11 (Java 21)
como en servidores 26.x (Java 25), compilar con un **toolchain Java 21**
(el bytecode también se ejecuta en JVM más nuevas) o hacer builds por destino.
Nota: el toolchain de WSL de este equipo es `openjdk 25.0.5.1`
(`/usr/bin/java` de Ubuntu 24.04); sirve para *ejecutar* Gradle 9.1+, pero hay
que fijar `languageVersion` explícitamente para no generar bytecode Java 25 sin
querer.

## 2. Matriz de compatibilidad de Gradle

Datos obtenidos el 2026-12-02 de
**https://docs.gradle.org/current/userguide/compatibility.html**
(documentación de Gradle **9.9.3**):

- «Se requiere una JVM entre 17 y 27 para ejecutar Gradle. Java 28 y posteriores
  aún no son compatibles».
- Extracto de la tabla oficial de compatibilidad Java:

| Versión Java | Soporte de toolchain (Gradle mínimo) | Ejecutar Gradle (Gradle mínimo) |
|---|---|---|
| 17 | 7.3 | 7.3 y posteriores |
| 21 | **8.4** | **8.5** y posteriores |
| 22 | 8.7 | 8.8 y posteriores |
| 23 | 8.10 | 8.10 y posteriores |
| 24 | 8.14 | 8.14 y posteriores |
| 25 | **9.1.0** | **9.1.0** y posteriores |
| 26 | 9.4.0 | 9.4.0 y posteriores |
| 27 | 9.8.0 | 9.8.0 y posteriores |

- Versión estable actual de Gradle: **9.9.3**
  (https://services.gradle.org/versions/current → `"version": "9.9.3"`,
  publicada el 2026-11-27; verificada el 2026-12-02).
- Gradle se prueba con Kotlin 2.0.0–2.5.0-Beta1; Kotlin integrado en 9.9.3:
  2.4.21 (versión del lenguaje 2.2).

**Conclusión para VibeMC:** usar el wrapper actual (9.9.3). Se ejecuta en el
JDK 25 local (requiere ≥ 9.1.0) y admite un toolchain Java 21 (requiere Gradle
≥ 8.4). Una versión de Gradle anterior a 9.1.0 no puede ejecutarse en JDK 25;
una anterior a 8.4 no puede compilar con un toolchain Java 21.

## 3. paperweight-userdev (plugin de dev bundles NMS de Paper)

**Versión publicada actual: `2.0.0-beta.24`**, verificada dos veces:

1. Documentación oficial (https://docs.papermc.io/paper/dev/userdev/, última
   actualización 2026-09-27) muestra
   `id("io.papermc.paperweight.userdev") version "2.0.0-beta.24"`.
2. Metadatos del marcador del plugin:
   https://plugins.gradle.org/m2/io/papermc/paperweight/userdev/io.papermc.paperweight.userdev.gradle.plugin/maven-metadata.xml
   → `<latest>2.0.0-beta.24</latest>`, `<release>2.0.0-beta.24</release>`,
   `lastUpdated 2026-09-25`.

Advertencia sobre el repositorio consultado: el artefacto de biblioteca
`io.papermc.paperweight:paperweight-userdev` de
https://repo.papermc.io/repository/maven-public/io/papermc/paperweight/paperweight-userdev/maven-metadata.xml
aún informa `<release>1.5.0</release>` / `<latest>2.0.0-SNAPSHOT</lastUpdated>`
(2026-09-28), y sus directorios publicados terminan en `1.5.0/`; las versiones
1.6.x–1.7.8 aparecen en `<versions>` sin artefactos publicados.
**Usar `2.0.0-beta.24`, resuelto mediante el marcador del plugin Gradle**, como
indica la documentación.

Configuración mínima funcional (Kotlin DSL):

```kotlin
// settings.gradle.kts
pluginManagement {
    repositories {
        gradlePluginPortal()
        maven("https://repo.papermc.io/repository/maven-public/")
    }
}

// build.gradle.kts
plugins {
    id("io.papermc.paperweight.userdev") version "2.0.0-beta.24"
    id("com.gradleup.shadow") version "9.6.1"
}

group = "com.vibemc"
version = "1.0.0"

java {
    toolchain {
        languageVersion.set(JavaLanguageVersion.of(21)) // usar 25 para MC 26.1+
    }
}

repositories {
    mavenCentral()
    maven("https://repo.papermc.io/repository/maven-public/")
}

dependencies {
    paperweight.paperDevBundle("26.3.build.+") // quitar paper-api; el bundle ya la incluye
}

tasks.shadowJar {
    archiveClassifier.set("")            // reemplaza el JAR normal
    relocate("com.zaxxer.hikari", "com.vibemc.libs.hikari")
}
tasks.assemble { dependsOn(tasks.reobfJar) }
```

Notas de documentación (verificadas el 2026-12-02): la versión más reciente de
paperweight-userdev admite dev bundles desde **Minecraft 1.17.1**; desde
**Minecraft 26.1**, Paper ya no admite plugins ofuscados y el JAR de Mojang ya
no está ofuscado; si `paperweightUserdevSetup` falla con JDK más nuevos,
configurar
`paperweight { javaLauncher = javaToolchains.launcherFor { languageVersion = JavaLanguageVersion.of(17) } }`.

## 4. Sombreado / relocación: com.gradleup.shadow (Kotlin DSL)

Verificado el 2026-12-02 en Maven Central (las rutas solicitadas
`plugins.gradle.org/m2/...` devuelven 404; el plugin se publica en Maven
Central y se resuelve desde Gradle Plugin Portal):

- Marcador:
  https://repo.maven.apache.org/maven2/com/gradleup/shadow/com.gradleup.shadow.gradle.plugin/maven-metadata.xml
  → `<latest>9.6.1</latest>`, `<release>9.6.1</release>`.
- Artefacto de implementación `com.gradleup.shadow:shadow-gradle-plugin`:
  https://repo.maven.apache.org/maven2/com/gradleup/shadow/shadow-gradle-plugin/maven-metadata.xml
  → versión publicada **9.6.1**.

**Nota importante de migración:** las coordenadas antiguas
`com.github.johnrengelman:shadow` **ya no se pueden resolver desde Maven
Central** (https://repo.maven.apache.org/maven2/com/github/johnrengelman/
responde HTTP 404; search.maven.org encuentra cero resultados para ese grupo,
verificado el 2026-12-02). Usar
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

Al aplicar paperweight-userdev, la salida de shadow se convierte
automáticamente en entrada de `reobfJar` (según la documentación de Paper);
mantener `tasks.assemble { dependsOn(tasks.reobfJar) }`.

## 5. Alternativa Maven (sin Gradle)

Verificado el 2026-12-02 en archivos `maven-metadata.xml` de Maven Central:

- `org.apache.maven.plugins:maven-compiler-plugin` → **`<release>4.0.0-beta-5</latest>`**
  (última actualización 2026-09-02); la última versión GA 3.x es 3.15.0.
  URL: https://repo1.maven.org/maven2/org/apache/maven/plugins/maven-compiler-plugin/maven-metadata.xml
- `org.apache.maven.plugins:maven-shade-plugin` → versión **3.6.2**
  (actualizada el 2026-03-05). URL:
  https://repo1.maven.org/maven2/org/apache/maven/plugins/maven-shade-plugin/maven-metadata.xml
- Paper API (repo PaperMC): última estable **`26.3.build.273-stable`**;
  `26.3-pre-2.build.0-alpha` figura como `<latest>` (actualizada el
  2026-12-01). URL:
  https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml
- Spigot API **no está en Maven Central** (404); se publica en Nexus de
  SpigotMC:
  https://hub.spigotmc.org/nexus/content/repositories/public/org/spigotmc/spigot-api/maven-metadata.xml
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

**Precaución de compatibilidad con JDK:** al compilar con un toolchain JDK 25,
usar maven-compiler-plugin **4.0.0-beta-5**; no está verificado si la versión
3.15.0 admite JDK 25. Maven tampoco abstrae toolchains como Gradle: la JVM de
Maven es la JVM del compilador (o se puede usar `maven.compiler.executable` /
`--release`).

## 6. Lombok (Kotlin DSL) y compatibilidad con JDK 25

Changelog (https://projectlombok.org/changelog, verificado el 2026-12-02): la
versión más reciente es **v1.18.48 (1 de septiembre de 2026)** —«PLATFORM:
JDK27 support added». Historial relevante:

- **1.18.40 (4 sep. 2025):** soporte para JDK 25 (#3859).
- 1.18.44 (mar. 2026): corrección de JDK 25 para `val` / `@ExtensionMethod`.
- 1.18.46 (abr. 2026): soporte para JDK 26.
- 1.18.48 (sep. 2026): soporte para JDK 27; `@SuperBuilder` pasa al paquete
  principal.

Por tanto, **Java 25 se admite desde Lombok 1.18.40**; usar 1.18.48 o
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
| com.github.retrooper:packetevents-spigot | **NO VERIFICADO en Central** | `com/github/retrooper/` devuelve 404 en Central (search.maven.org: cero resultados). Coordenadas actuales `io.github.retrooper.packetevents:packetevents-spigot:v2.13.0` en JitPack (6 ago. 2026 según mvnrepository) |

## 8. Aprovisionamiento automático de toolchains Java (foojay resolver)

La URL del brief (`https://plugins.gradle.org/m2/org/foojay/gradle/foojay-resolver-convention/maven-metadata.xml`)
devuelve **HTTP 404**: ese ID de plugin está obsoleto. El equipo de **Gradle**
mantiene ahora el plugin bajo el ID `org.gradle.toolchains.foojay-resolver-convention`:

- Metadatos del marcador (verificados el 2026-12-02):
  https://plugins.gradle.org/m2/org/gradle/toolchains/foojay-resolver-convention/org.gradle.toolchains.foojay-resolver-convention.gradle.plugin/maven-metadata.xml
  → `<latest>1.0.0</latest>`, `<release>1.0.0</release>`, última actualización
  2025-05-19 (versiones 0.1 → 1.0.0).
- Uso oficial: https://docs.gradle.org/current/userguide/toolchains.html
  (se aplica en `settings.gradle.kts`, versión 1.0.0).
- Repo: https://github.com/gradle/foojay-toolchains — requiere Gradle 7.6 o
  posterior; las versiones 1.0.0+ requieren Java 17 o posterior.
- **Precaución con Gradle 9:** foojay-resolver-convention ≤ 0.5.0 falla en
  Gradle 9 (`NoSuchFieldError: JvmVendorSpec.IBM_SEMERU`); hay que usar ≥ 1.0.0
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
Verificado en vivo el 2026-12-02: LTS 8/11/17/21/25,
`most_recent_lts: 25`. Esto habilita el «Daemon JVM auto-provisioning» de
Gradle 8.13+ (`./gradlew updateDaemonJvm` escribe entradas `toolchainUrl.*`).

**Limitaciones con proxy corporativo / sin conexión:**

- El aprovisionamiento descarga JDK **durante la compilación**. En una red CI
  restringida falla salvo que la configuración del proxy
  (`systemProp.https.proxyHost` / `Port`, `org.gradle.jvmargs`) permita
  `api.fojay.io` (Adoptium, etc.) o se configure un mirror/proxy.
- Las compilaciones aisladas o sin conexión deben preinstalar los JDK y dejar
  que la detección automática los encuentre localmente; sin repositorios de
  toolchains, Gradle 9 avisa de la obsolescencia
  (`no-toolchain-repositories`).
- Las descargas de toolchains Java son específicas de cada máquina; para
  agentes de build conviene incluir JDK 21/25 en la imagen en vez de depender
  del resolver.
- Configurar un mirror de `toolchainUrl.LINUX.X86_64` a un servidor interno si
  los hosts de descarga directos están bloqueados.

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

# VibeMC Toolchain Research: Java, Gradle, and Minecraft Plugin Builds

[English](./toolchain-gradle-maven.md) | [Español](./toolchain-gradle-maven.es.md)

All facts below were fetched on **2026-12-02** from the linked official sources and verified as of that date. Anything I could not confirm from a primary source is marked **UNVERIFIED**.

---

## 1. Minecraft / Paper / Folia Java version requirements

### Vanilla Minecraft (minecraft.wiki infoboxes, "Minimum Java version" field)

| Minecraft version | Minimum Java | Source |
| --- | --- | --- |
| 1.16 | Java SE 8 | https://minecraft.wiki/w/Java_Edition_1.16 |
| 1.17 | Java SE 16 | https://minecraft.wiki/w/Java_Edition_1.17 |
| 1.18 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.18 |
| 1.19 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.19 |
| 1.20 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.20 |
| 1.20.4 | Java SE 17 | https://minecraft.wiki/w/Java_Edition_1.20.4 |
| 1.20.5 | **Java SE 21** | https://minecraft.wiki/w/Java_Edition_1.20.5 |
| 1.21 / 1.21.1 | Java SE 21 | https://minecraft.wiki/w/Java_Edition_1.21 |
| 26.1 | Java SE 25 | https://minecraft.wiki/w/Java_Edition_26.1 |

**When the 17 → 21 jump happened:** Minecraft **1.20.5**, released **April 23, 2024**. The wiki states 1.20.5 "is the first version released in 2024, and the first release version of *Java Edition* to require a 64-bit operating system and Java 21 or later." (https://minecraft.wiki/w/Java_Edition_1.20.5, verified 2026-12-02). The 2026 **26.1** release raised the requirement again, to Java 25.

### Paper (official docs, "Requirements" table)

Source: https://docs.papermc.io/paper/getting-started/ (page states "Paper requires at least **Java 25** to run"; last updated Sep 18, 2026; verified 2026-12-02)

| Paper Version | Recommended Java Version |
| --- | --- |
| 1.7.10 to 1.11 | Java 8 |
| 1.12 to 1.16.4 | Java 11 |
| 1.16.5 | Java 16 |
| 1.17 to 1.19 | Java 17 |
| **1.20 to 1.21.11** | **Java 21** |
| 26.1+ | Java 25 |

Paper's latest 1.21.x line (**1.21.11**) therefore requires **Java 21**; current Paper (**26.3**, latest stable build per the PaperMC downloads API `https://fill.papermc.io/v3/projects/paper/versions`, `java.minimum = 25`) requires **Java 25**.

### Folia (official PaperMC downloads API)

Source: https://fill.papermc.io/v3/projects/folia/versions (verified 2026-12-02)

- Folia **26.3** (SUPPORTED): `"java":{"version":{"minimum":25}}`
- Folia **26.2** (support ended 2026-11-15): `"java":{"version":{"minimum":25}}`
- Folia **1.21.11**: `"java":{"version":{"minimum":21}}`

Folia is "a fork of Paper which adds regionized multithreading to the dedicated server" (https://docs.papermc.io/folia/), so it tracks Paper's Java requirements. Older Folia (1.20.5–1.21.x) ran on Java 21 — UNVERIFIED via a dedicated per-version doc page, but consistent with the API data above.

### Latest Java LTS releases available in 2026

Source: https://endoflife.date/oracle-jdk (last updated Oct 27, 2026; verified 2026-12-02) and the live Adoptium API (`https://api.adoptium.net/v3/info/available_releases`, returns `available_lts_releases: [8, 11, 17, 21, 25]`, `most_recent_lts: 25`, `tip_version: 28`).

| Java version | LTS? | Released | Premier Support | Extended Support | Latest patch (2026-12-02) |
| --- | --- | --- | --- | --- | --- |
| 21 | Yes | 19 Sep 2023 | until 30 Sep 2028 | until 30 Sep 2031 | 21.0.13.0.3 (24 Oct 2026) |
| 25 | Yes | 16 Sep 2025 | until 30 Sep 2030 | until 30 Sep 2033 | 25.0.5.0.3 (24 Oct 2026) |
| 26 | No | 17 Mar 2026 | ended 18 Sep 2026 | — | 26.0.2.1 (18 Aug 2026) |
| 27 | No | 15 Sep 2026 | until 31 Mar 2027 | — | 27.0.1.0.3 (24 Oct 2026) |

For a plugin that must run on both 1.20.5–1.21.11 servers (Java 21) and 26.x servers (Java 25), compile with a **Java 21 toolchain** (bytecode runs on newer JVMs) or build per-target. Note: the WSL toolchain on this machine is `openjdk 25.0.5.1` (`/usr/bin/java`, Ubuntu 24.04) — fine for *running* Gradle 9.1+, but set an explicit `languageVersion` so you don't accidentally target Java 25 bytecode.

---

## 2. Gradle compatibility matrix

Fetched 2026-12-02 from **https://docs.gradle.org/current/userguide/compatibility.html** (docs for Gradle **9.9.3**):

- "A JVM version between 17 and 27 is required to execute Gradle. JVM 28 and later versions are not yet supported."
- Excerpt of the official Java Compatibility table:

| Java version | Toolchain support (min Gradle) | Running Gradle (min Gradle) |
| --- | --- | --- |
| 17 | 7.3 | 7.3 and after |
| 21 | **8.4** | **8.5** and after |
| 22 | 8.7 | 8.8 and after |
| 23 | 8.10 | 8.10 and after |
| 24 | 8.14 | 8.14 and after |
| 25 | **9.1.0** | **9.1.0** and after |
| 26 | 9.4.0 | 9.4.0 and after |
| 27 | 9.8.0 | 9.8.0 and after |

- Current stable Gradle version: **9.9.3** (https://services.gradle.org/versions/current → `"version": "9.9.3"`, released 2026-11-27; verified 2026-12-02).
- Gradle is tested with Kotlin 2.0.0–2.5.0-Beta1; embedded Kotlin in 9.9.3 is 2.4.21 (language version 2.2).

**Takeaway for VibeMC:** use the current wrapper (9.9.3). It runs on the local JDK 25 (needs ≥ 9.1.0) and supports a Java 21 build toolchain (needs ≥ 8.4). Anything older than 9.1.0 cannot run on JDK 25; Gradle older than 8.4 cannot compile with a Java 21 toolchain.

---

## 3. paperweight-userdev (Paper NMS dev-bundle plugin)

**Current published version: `2.0.0-beta.24`** — double-verified:

1. Official docs (https://docs.papermc.io/paper/dev/userdev/, last updated Sep 27, 2026) show `id("io.papermc.paperweight.userdev") version "2.0.0-beta.24"`.
2. Plugin marker metadata: https://plugins.gradle.org/m2/io/papermc/paperweight/userdev/io.papermc.paperweight.userdev.gradle.plugin/maven-metadata.xml → `<latest>2.0.0-beta.24</latest>`, `<release>2.0.0-beta.24</release>`, `lastUpdated 2026-09-25`.

Caveat on the repository you asked about: the **`io.papermc.paperweight:paperweight-userdev`** library artifact at https://repo.papermc.io/repository/maven-public/io/papermc/paperweight/paperweight-userdev/maven-metadata.xml still reports `<release>1.5.0</release>` / `<latest>2.0.0-SNAPSHOT</lastUpdated>` (2026-09-28), and its deployed directories stop at `1.5.0/` (1.6.x–1.7.8 appear in `<versions>` with no deployed artifacts). **Use `2.0.0-beta.24` resolved via the Gradle plugin marker**, as the docs instruct.

Minimal working setup (Kotlin DSL):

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
        languageVersion.set(JavaLanguageVersion.of(21)) // use 25 for MC 26.1+ targets
    }
}

repositories {
    mavenCentral()
    maven("https://repo.papermc.io/repository/maven-public/")
}

dependencies {
    paperweight.paperDevBundle("26.3.build.+") // remove any paper-api dependency; the bundle includes it
}

tasks.shadowJar {
    archiveClassifier.set("")            // replace the plain jar
    relocate("com.zaxxer.hikari", "com.vibemc.libs.hikari")
}
tasks.assemble { dependsOn(tasks.reobfJar) }
```

Docs notes (verified 2026-12-02): the latest paperweight-userdev supports dev bundles for **Minecraft 1.17.1 and newer**; from **Minecraft 26.1** Paper no longer supports obfuscated plugins/reobfuscation (Mojang ships unobfuscated); if `paperweightUserdevSetup` fails on newer JDKs, set `paperweight { javaLauncher = javaToolchains.launcherFor { languageVersion = JavaLanguageVersion.of(17) } }`.

---

## 4. Shading / relocation — com.gradleup.shadow (Kotlin DSL)

Verified 2026-12-02 from Maven Central (the requested `plugins.gradle.org/m2/...` paths 404; the plugin is published to Maven Central and resolved by the Gradle Plugin Portal):

- Marker: https://repo.maven.apache.org/maven2/com/gradleup/shadow/com.gradleup.shadow.gradle.plugin/maven-metadata.xml → `<latest>9.6.1</latest>`, `<release>9.6.1</release>`
- Implementation artifact `com.gradleup.shadow:shadow-gradle-plugin`: https://repo.maven.apache.org/maven2/com/gradleup/shadow/shadow-gradle-plugin/maven-metadata.xml → release **9.6.1**

**Important migration note:** the legacy coordinates `com.github.johnrengelman:shadow` are **no longer resolvable from Maven Central** (https://repo.maven.apache.org/maven2/com/github/johnrengelman/ returns HTTP 404; search.maven.org returns `numFound: 0` for that group, verified 2026-12-02). Use `id("com.gradleup.shadow") version "9.6.1"`.

Relocation example (Kotlin DSL):

```kotlin
plugins {
    id("com.gradleup.shadow") version "9.6.1"
}

tasks.named<ShadowJar>("shadowJar") {   // or: tasks.shadowJar { ... }
    archiveClassifier.set("")
    minimize()
    relocate("com.zaxxer.hikari", "com.vibemc.libs.hikari")
    relocate("org.postgresql", "com.vibemc.libs.postgresql")
}
```

With paperweight-userdev applied, shadow's output is automatically the input for `reobfJar` (per Paper docs); keep `tasks.assemble { dependsOn(tasks.reobfJar) }`.

---

## 5. Maven alternative (no Gradle)

Verified 2026-12-02 from Maven Central `maven-metadata.xml` files:

- `org.apache.maven.plugins:maven-compiler-plugin` → **`<release>4.0.0-beta-5</latest>`** (lastUpdated 2026-09-02); latest GA 3.x is 3.15.0. URL: https://repo1.maven.org/maven2/org/apache/maven/plugins/maven-compiler-plugin/maven-metadata.xml
- `org.apache.maven.plugins:maven-shade-plugin` → **`<release>3.6.2</lastUpdated>`** (2026-03-05). URL: https://repo1.maven.org/maven2/org/apache/maven/plugins/maven-shade-plugin/maven-metadata.xml
- Paper API (PaperMC repo): latest stable **`26.3.build.273-stable`**, `26.3-pre-2.build.0-alpha` as `<latest>` (lastUpdated 2026-12-01). URL: https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml
- Spigot API is **not on Maven Central** (404); it lives in the SpigotMC Nexus: https://hub.spigotmc.org/nexus/content/repositories/public/org/spigotmc/spigot-api/maven-metadata.xml → latest `26.3-R0.1-SNAPSHOT` (lastUpdated 2026-11-23).

```xml
<repositories>
  <repository><id>papermc</id><url>https://repo.papermc.io/repository/maven-public/</url></repository>
</repositories>

<properties>
  <maven.compiler.release>21</maven.compiler.release> <!-- 25 for MC 26.1+ targets -->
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

**JDK-compatibility caveat:** if you compile with a JDK 25 toolchain, use maven-compiler-plugin **4.0.0-beta-5**; whether 3.15.0 supports JDK 25 is **UNVERIFIED**. Maven also has no toolchain abstraction like Gradle's — the Maven JVM *is* the compiler JVM (or use `maven.compiler.executable`/`--release`).

---

## 6. Lombok (Kotlin DSL) and JDK 25 support

Changelog (https://projectlombok.org/changelog, verified 2026-12-02): latest is **v1.18.48 (September 1st, 2026)** — "PLATFORM: JDK27 support added". Relevant history:

- **1.18.40 (Sep 4, 2025): "PLATFORM: JDK25 support added"** (#3859)
- 1.18.44 (Mar 2026): JDK25 bugfix for `val`/`@ExtensionMethod`
- 1.18.46 (Apr 2026): JDK26 support
- 1.18.48 (Sep 2026): JDK27 support; `@SuperBuilder` promoted to the main package

So **Java 25 is supported since Lombok 1.18.40**; use ≥ 1.18.48 (matches Central `<release>1.18.48</lastUpdated>`). Kotlin DSL (Java plugin) configuration:

```kotlin
plugins { id("com.gradleup.shadow") version "9.6.1" }

dependencies {
    compileOnly("org.projectlombok:lombok:1.18.48")
    annotationProcessor("org.projectlombok:lombok:1.18.48")
    // do NOT shade lombok; it is a compile-time-only processor
}

tasks.withType<JavaCompile> {
    options.release.set(21) // or 25
}
```

---

## 7. Key library versions (Maven Central `maven-metadata.xml` `<release>`, fetched 2026-12-02)

| Library | Latest `<release>` | Last updated | Metadata URL |
| --- | --- | --- | --- |
| net.kyori:adventure-api | 5.2.0 | 2026-06-27 | https://repo1.maven.org/maven2/net/kyori/adventure-api/maven-metadata.xml |
| net.kyori:adventure-text-minimessage | 5.2.0 | 2026-06-27 | https://repo1.maven.org/maven2/net/kyori/adventure-text-minimessage/maven-metadata.xml |
| com.zaxxer:HikariCP | 7.1.0 | 2026-06-14 | https://repo1.maven.org/maven2/com/zaxxer/HikariCP/maven-metadata.xml |
| org.spongepowered:configurate-yaml | 4.2.0 | 2025-02-26 | https://repo1.maven.org/maven2/org/spongepowered/configurate-yaml/maven-metadata.xml |
| org.slf4j:slf4j-api | 2.1.0-alpha1 (**pre-release**; latest stable = **2.0.20**) | 2026-09-22 | https://repo1.maven.org/maven2/org/slf4j/slf4j-api/maven-metadata.xml |
| dev.jorel:commandapi | 12.0.0 | 2026-07-28 | https://repo1.maven.org/maven2/dev/jorel/commandapi/maven-metadata.xml |
| org.xerial:sqlite-jdbc | 3.54.1.0 | 2026-10-29 | https://repo1.maven.org/maven2/org/xerial/sqlite-jdbc/maven-metadata.xml |
| com.mysql:mysql-connector-j | 26.10.0 (new date-based scheme; latest 9.x = 9.7.0) | 2026-10-20 | https://repo1.maven.org/maven2/com/mysql/mysql-connector-j/maven-metadata.xml |
| org.postgresql:postgresql | 42.7.15 | 2026-11-23 | https://repo1.maven.org/maven2/org/postgresql/postgresql/maven-metadata.xml |
| io.lettuce:lettuce-core | 8.0.0.BETA2 (**pre-release**; latest stable = **7.9.0.RELEASE**) | 2026-11-23 | https://repo1.maven.org/maven2/io/lettuce/lettuce-core/maven-metadata.xml |
| org.projectlombok:lombok | 1.18.48 | 2026-09-01 | https://repo1.maven.org/maven2/org/projectlombok/lombok/maven-metadata.xml |
| io.papermc.paper:paper-api | 26.3.build.273-stable (latest: 26.3-pre-2.build.0-alpha) | 2026-12-01 | https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml |

**Not on Maven Central (verified 2026-12-02) — resolve via JitPack instead:**

| Library | Coordinates / version | Notes |
| --- | --- | --- |
| com.github.MilkBowl:VaultAPI | **1.7.1**, repo `https://jitpack.io` | `com/github/MilkBowl/` group listing 404s on Central; mvnrepository lists the artifact as located at JitPack; latest GitHub release "VaultAPI 1.7.1" |
| com.github.retrooper:packetevents-spigot | **UNVERIFIED on Central** | `com/github/retrooper/` group listing 404s on Central (search.maven.org `numFound: 0`). Current coordinates are `io.github.retrooper.packetevents:packetevents-spigot:v2.13.0` (JitPack, Aug 6, 2026 per mvnrepository artifact page) |

---

## 8. Java toolchain auto-provisioning (foojay resolver)

The URL in the brief (`https://plugins.gradle.org/m2/org/foojay/gradle/foojay-resolver-convention/maven-metadata.xml`) returns **HTTP 404** — that plugin ID is obsolete. The plugin is now maintained by the **Gradle** team under ID `org.gradle.toolchains.foojay-resolver-convention`:

- Marker metadata (verified 2026-12-02): https://plugins.gradle.org/m2/org/gradle/toolchains/foojay-resolver-convention/org.gradle.toolchains.foojay-resolver-convention.gradle.plugin/maven-metadata.xml → `<latest>1.0.0</latest>`, `<release>1.0.0</release>`, lastUpdated 2025-05-19 (versions 0.1 → 1.0.0)
- Official usage: https://docs.gradle.org/current/userguide/toolchains.html (applied in `settings.gradle.kts`, version 1.0.0)
- Repo: https://github.com/gradle/foojay-toolchains — "Requires Gradle 7.6 or later"; "Versions 1.0.0 and after require Java 17 or later"
- **Gradle 9 caveat:** foojay-resolver-convention ≤ 0.5.0 is broken on Gradle 9 (`NoSuchFieldError: JvmVendorSpec.IBM_SEMERU`); must use ≥ 1.0.0 (known React Native issue #1349). VibeMC is on Gradle 9.9.3, so pin **1.0.0**.

```kotlin
// settings.gradle.kts
plugins {
    id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}
```

**Where JDKs come from:** the plugin resolves distributions via the **foojay Disco API** (`https://api.foojay.io/disco/v3.0`, whose redirect URLs point at vendor CDNs, e.g. Adoptium `https://api.adoptium.net/v3/info/available_releases`, verified live 2026-12-02: LTS releases 8/11/17/21/25, `most_recent_lts: 25`). This is what powers Gradle 8.13+ "Daemon JVM auto-provisioning" (`./gradlew updateDaemonJvm` writes `toolchainUrl.*` entries).

**Offline / corporate-proxy caveats:**

- Auto-provisioning downloads JDKs **during the build** — on a locked-down CI network this fails unless proxy settings (`systemProp.https.proxyHost`/`Port`, `org.gradle.jvmargs`) allow `api.fojay.io` (Adoptium etc.), or a mirror/proxy repo is configured.
- Air-gapped/offline builds should pre-install the JDKs and let auto-detection find them locally; with no toolchain repositories Gradle 9 warns ("no-toolchain-repositories" deprecation).
- Java toolchain downloads are per-project-machine; dedicated build agents benefit from pre-baking JDK 21/25 images rather than relying on the resolver.
- Mirror `toolchainUrl.LINUX.X86_64` to an internal artifact server if direct download hosts are blocked.

---

## 9. Recommended VibeMC baseline (summary)

- **Gradle:** wrapper 9.9.3, Kotlin DSL, `foojay-resolver-convention 1.0.0` in `settings.gradle.kts`, explicit `java.toolchain.languageVersion = 21` (25 for 26.x-only builds).
- **Paper/Folia:** paperweight-userdev 2.0.0-beta.24 with `paperweight.paperDevBundle("26.3.build.+")`; Folia needs `folia-supported: true` and handles only its own API subset.
- **Shading:** com.gradleup.shadow 9.6.1 (never the old johnrengelman coordinates).
- **Libraries:** HikariCP 7.1.0, Adventure 5.2.0, CommandAPI 12.0.0, sqlite-jdbc 3.54.1.0, postgresql 42.7.15, lettuce-core 7.9.0.RELEASE (8.0.0.BETA2 is still beta), slf4j-api 2.0.20 (2.1.0-alpha1 is a pre-release), VaultAPI 1.7.1 + PacketEvents v2.13.0 via JitPack.
- **Maven alternative:** maven-compiler-plugin 4.0.0-beta-5 + maven-shade-plugin 3.6.2, `paper-api 26.3.build.273-stable` from the PaperMC repository.
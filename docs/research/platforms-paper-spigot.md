# Fact sheet: Paper / Spigot plugin platforms

[English](./platforms-paper-spigot.md) | [Español](./platforms-paper-spigot.es.md)

*Compiled 2026-12-02. Every claim below carries the official source URL it was read from, with access date "verified on 2026-12-02". Anything not directly readable from an official page is marked UNVERIFIED.*

---

## 1. PaperMC — versions, repository, coordinates, JavaDocs

### 1.1 Supported Minecraft versions (Paper)

Source: PaperMC "fill" v3 API, project `paper` — https://fill.papermc.io/v3/projects/paper (verified on 2026-12-02)

| Version family | Minecraft versions offered |
| --- | --- |
| 26.x (new scheme) | 26.3 (26.3, 26.3-rc-3), 26.2 (26.2, 26.2-rc-2), 26.1 (26.1.2, 26.1.1) |
| 1.21 | 1.21.11 (rc3, rc2, rc1, pre5–pre3), 1.21.10, 1.21.9 (+rc1/pre4–pre2), 1.21.8, 1.21.7, 1.21.6, 1.21.5, 1.21.4, 1.21.3, 1.21.1, 1.21 |
| 1.20 | 1.20.6, 1.20.5, 1.20.4, 1.20.2, 1.20.1, 1.20 |
| 1.19 – 1.12 | 1.19.4, 1.19.3, 1.19.2, 1.19.1, 1.19 / 1.18.2, 1.18.1, 1.18 / 1.17.1, 1.17 / 1.16.5, 1.16.4, 1.16.3, 1.16.2, 1.16.1 / 1.15.2, 1.15.1, 1.15 / 1.14.4–1.14 / 1.13.2, 1.13.1, 1.13, 1.13-pre7 / 1.12.2, 1.12.1, 1.12 |
| Legacy | 1.11.2, 1.10.2, 1.9.4, 1.8.8, 1.7.10 |

**Latest stable Paper build (as of 2026-12-02): Paper 26.3, build 273** — `paper-26.3-273.jar`, published 2026-12-01. Evidence line (fill v3, `?channel=STABLE`, first entry): `{"id":273,"time":"2026-12-01T09:41:35Z","channel":"STABLE", ... "name":"paper-26.3-273.jar"}`.
Source: https://fill.papermc.io/v3/projects/paper/versions/26.3/builds?channel=STABLE (verified on 2026-12-02)

**Important version-string change.** Paper's docs state it explicitly: *"Before `26.1` (`1.21.11` and below), the version string format used was `{VERSION}-R0.1-SNAPSHOT`, with no way to reference a specific build."* From 26.1 the format is `{VERSION}.build.N-{stable|alpha|beta}`.
Source: https://docs.papermc.io/paper/dev/project-setup/ (verified on 2026-12-02)

### 1.2 Official Maven repository

| Item | Value |
| --- | --- |
| Repository URL | `https://repo.papermc.io/repository/maven-public/` |
| Repository id in Gradle | `papermc` (docs' own example sets `name = "papermc"`) |

Sources: https://docs.papermc.io/paper/dev/project-setup/ , https://docs.papermc.io/paper/dev/userdev/ (verified on 2026-12-02)

### 1.3 Paper API coordinates

- Group/artifact: `io.papermc.paper:paper-api`; official docs snippet `compileOnly("io.papermc.paper:paper-api:26.3.build.+")` (a Maven tab exists but is labelled "Maven (Discouraged)").
Source: https://docs.papermc.io/paper/dev/project-setup/ (verified on 2026-12-02)

Real published versions, read from the live metadata file:
https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml (verified on 2026-12-02)

| Kind | Value found in `maven-metadata.xml` |
| --- | --- |
| `<release>` / `<latest>` | `26.3-pre-2.build.0-alpha` |
| Highest published `-stable` | `26.3.build.271-stable` |
| Build channels for 26.3 in the file | `-alpha` 26.3.build.3–173, `-beta` 26.3.build.134–174, `-stable` 26.3.build.175–271 |
| Legacy-style versions still present | `1.21.11-R0.1-SNAPSHOT` … `1.17-R0.1-SNAPSHOT` (plus `1.21.5-no-moonrise-SNAPSHOT`) |
| `lastUpdated` | `20261201094423` |

A current dependency declaration is `io.papermc.paper:paper-api:26.3.build.+` or the pinned `io.papermc.paper:paper-api:26.3.build.271-stable`.

### 1.4 JavaDocs

- Paper API JavaDocs: **https://jd.papermc.io/paper** — the page currently renders as "paper-api 26.3.build.258-stable API", described as "Bukkit, the plugin development framework." (verified on 2026-12-02)
- Folia API JavaDocs: **https://jd.papermc.io/folia** (linked from every docs page header). (verified on 2026-12-02)
- Notable packages: `org.bukkit.*`, `org.spigotmc.*`, `io.papermc.paper.plugin.bootstrap`, `io.papermc.paper.plugin.loader`, `io.papermc.paper.plugin.lifecycle.event.*`, `io.papermc.paper.threadedregions.scheduler` (Folia schedulers, inside paper-api). (verified on 2026-12-02)

---

## 2. Plugin descriptor: `plugin.yml` vs `paper-plugin.yml`

### 2.1 Availability of `paper-plugin.yml`

Paper's docs carry an archived copy of the "Paper Plugins" guide under **`/paper/1.19/...`**, last updated 2023-06-11, describing `paper-plugin.yml` with `bootstrapper:` and `loader:` keys — so the format has existed **since the 1.19 documentation line** (exact first release build: UNVERIFIED from these pages alone). The current docs still label it experimental: *"This is experimental and may be subject to change."*
Sources: https://docs.papermc.io/paper/1.19/dev/getting-started/paper-plugins , https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ (verified on 2026-12-02)

### 2.2 Comparison

| Aspect | `plugin.yml` (Bukkit format) | `paper-plugin.yml` (Paper format) |
| --- | --- | --- |
| Runs on Spigot | Yes | No — Paper-only loader |
| Commands | Declared in `commands:` YAML | **Not supported** — register via Brigadier Command API |
| Dependency order | `depend` / `softdepend` / `loadbefore` flat lists | `dependencies.bootstrap` + `dependencies.server` structured map |
| Bootstrapper / loader | `paper-plugin-loader:` key only | `bootstrapper:` + `loader:` keys |
| Classloading | Legacy shared model | Isolated unless `join-classpath: true` |
| Mappings assumption | Spigot-mapped unless manifest says otherwise | Mojang-mapped |

Sources: https://docs.papermc.io/paper/dev/plugin-yml/ , https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ (verified on 2026-12-02)

### 2.3 `plugin.yml` keys (Paper's reference page)

Required: `name`, `version`, `main`.
Optional: `description`, `author` / `authors`, `contributors`, `website`, `api-version`, `load` (`STARTUP`|`POSTWORLD`, default `POSTWORLD`), `prefix`, `libraries`, `permissions`, `default-permission`, `commands`, `depend`, `softdepend`, `loadbefore`, `provides`, plus Paper-specific `paper-plugin-loader` and `paper-skip-libraries`.
Key semantics: `api-version` accepts **1.13 – 26.3** and, if omitted, the plugin loads as a legacy plugin with a console warning; a missing `depend` plugin blocks loading, `softdepend` only affects functionality.
Source: https://docs.papermc.io/paper/dev/plugin-yml/ (verified on 2026-12-02)

### 2.4 Bootstrap API

`io.papermc.paper.plugin.bootstrap.PluginBootstrap` declares two methods — `bootstrap(BootstrapContext)` and `createPlugin(PluginProviderContext)` (which lets you pass constructor arguments to your `JavaPlugin`). Docs note the bootstrapper runs *"before the `MinecraftServer` instance is created"* and that most Bukkit API calls there may return null or throw.
Companion interfaces: `io.papermc.paper.plugin.loader.PluginLoader` (classpath building; `JarLibrary`, `MavenLibraryResolver`) and `io.papermc.paper.plugin.lifecycle.event.LifecycleEventManager`.
Sources: https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ , https://docs.papermc.io/paper/dev/lifecycle (verified on 2026-12-02)

### 2.5 `LifecycleEvents` and dependency declaration

`io.papermc.paper.plugin.lifecycle.event.types.LifecycleEvents` is used with `LifecycleEventManager<Plugin>` (`Plugin#getLifecycleManager()`) or `LifecycleEventManager<BootstrapContext>` (`BootstrapContext#getLifecycleManager()`). Handlers are created with `LifecycleEvents.SOME_EVENT.newHandler(...)`, optionally configured via `.priority(n)` / `.monitor()`, then `registerEventHandler(config)`.
Source: https://docs.papermc.io/paper/dev/lifecycle (verified on 2026-12-02)

Dependency / load-order syntax in `paper-plugin.yml` (verbatim structure from the docs):

```yaml
dependencies:
  bootstrap:
    RegistryPlugin:
      load: BEFORE        # BEFORE | AFTER | OMIT  (default OMIT)
      required: true      # default true
      join-classpath: true # default true
  server:
    RequiredPlugin:
      load: AFTER
      required: true
      join-classpath: false
```

- `load` is *"whether this plugin should load before or after **your** plugin"*; `OMIT` has undefined ordering.
- Paper plugins **do not** use the `dependencies` field for load order — the Bukkit `depend`/`softdepend` lists are ignored for ordering.
- Cycles are **not** auto-resolved: the server logs `Circular plugin loading detected` and refuses to start.
Also required for Folia targets, in either descriptor: `folia-supported: true`.
Sources: https://docs.papermc.io/paper/dev/getting-started/paper-plugins/ , https://docs.papermc.io/paper/dev/folia-support/ (verified on 2026-12-02)

---

## 3. paperweight-userdev

| Item | Value |
| --- | --- |
| Gradle plugin id | `io.papermc.paperweight.userdev` |
| Current version (docs) | `2.0.0-beta.24` |
| Version confirmation | Plugin Portal metadata lists `2.0.0-beta.24` as `<latest>`/`<release>` |
| Paper Maven copy | https://repo.papermc.io/repository/maven-public/io/papermc/paperweight/paperweight-userdev/maven-metadata.xml shows SNAPSHOTs only (`<release>1.5.0`, `<latest>2.0.0-SNAPSHOT`) |

Sources: https://docs.papermc.io/paper/dev/userdev/ , https://plugins.gradle.org/m2/io/papermc/paperweight/paperweight-userdev/maven-metadata.xml (verified on 2026-12-02)

What it provides:
- A **dev bundle** dependency, declared as `paperweight.paperDevBundle("26.3.build.+")`. The docs state: *"You should remove any dependency on the Paper API, as the dev bundle includes that."*
- Access to server internals (NMS) during development — *"the only supported way of accessing server internals, as redistributing the server JAR is against the Minecraft EULA."*
- **Mojang-mapped** dev artifacts: the `-dev` JAR in `build/libs` is Mojang-mapped and *"will not work on non-Paper servers"*; `reobfJar` produces the Spigot-mapped runtime JAR.
- **Reobfuscation removed for 26.1+**: *"From Minecraft version 26.1 onwards, Paper no longer supports obfuscated plugins due to Mojang themselves removing obfuscation of their server JAR… the reobfuscation function no longer works for dev bundles for 26.1+."*
- Mappings selectable via `paperweight.reobfArtifactConfiguration = ...ReobfArtifactConfiguration.MOJANG_PRODUCTION` (or `REOBF_PRODUCTION`).

Repositories needed: `pluginManagement` must include both `gradlePluginPortal()` and `maven("https://repo.papermc.io/repository/maven-public/")`, since paperweight-userdev pre-release versions are only on Paper's Maven repo.
Source: https://docs.papermc.io/paper/dev/userdev/ (verified on 2026-12-02)

---

## 4. Spigot

| Item | Value |
| --- | --- |
| API artifact | `org.spigotmc:spigot-api` |
| Full server artifact | `org.spigotmc:spigot` (requires local BuildTools install for NMS) |
| Official Maven repo | `https://hub.spigotmc.org/nexus/content/groups/public/` |
| Snapshot repo URL | `https://hub.spigotmc.org/nexus/content/repositories/snapshots/` (returns spigot-api metadata; verified on 2026-12-02) |
| Releases repo URL | `https://hub.spigotmc.org/nexus/content/repositories/releases/` — `spigot-api/maven-metadata.xml` there returned **HTTP 404**, so `spigot-api` is served from snapshots/public, not `releases` |
| Latest version | `26.3-R0.1-SNAPSHOT` |

Sources: https://www.spigotmc.org/wiki/spigot-maven/ , https://www.spigotmc.org/wiki/spigot-gradle/ , https://hub.spigotmc.org/nexus/content/groups/public/org/spigotmc/spigot-api/maven-metadata.xml (verified on 2026-12-02)

**Version scheme follows MC versions.** The metadata enumerates `1.8-R0.1-SNAPSHOT` … `1.21.11-R0.1-SNAPSHOT`, then `26.1-R0.1-SNAPSHOT`, `26.1.1-`, `26.1.2-`, `26.2-` and `26.3-R0.1-SNAPSHOT` — confirming the `1.21.4-R0.1-SNAPSHOT` style and that Spigot adopted the new `26.x` numbering in lockstep. `lastUpdated = 20261123204233`.

**What the repo does / does not contain** (Spigot wiki, verbatim): *"this repository does not provide the implementation artifacts. Developers wishing to use internal, version-dependent code (e.g. CraftBukkit or NMS classes) must run BuildTools to install those artifacts to their local Maven repository."* It provides two artifacts relevant to plugin development: the Bukkit API and the Spigot API; *"Developers unsure of which artifact to include should default to using the Spigot API."*

**plugin.yml on Spigot** uses the same Bukkit descriptor as §2.3 (`name`, `version`, `main`, `api-version`, `depend`, `softdepend`, `loadbefore`, `commands`, `permissions`, …). Spigot's canonical side reference is https://www.spigotmc.org/wiki/spigot-plugin-development/ (verified on 2026-12-02); its Maven example pins `org.spigotmc:spigot-api:1.21.11-R0.1-SNAPSHOT` with `<scope>provided</scope>`.

---

## 5. The modern Paper bootstrap concept, and where load order is declared

Paper splits plugin startup into: **Loader** (classpath preparation, `PluginLoader#classloader(PluginClasspathBuilder)`) → **Bootstrap** (`PluginBootstrap`, before `MinecraftServer` exists) → **Load/Enable** (`JavaPlugin`, `onEnable`). Early registration — Brigadier commands, registry entries, datapack discovery — goes through the `LifecycleEventManager` from the `BootstrapContext`, or later via `Plugin#getLifecycleManager()`.
Source: https://docs.papermc.io/paper/dev/lifecycle (verified on 2026-12-02)

**Where to declare load order:** in `plugin.yml` use `depend` / `softdepend` / `loadbefore`; in `paper-plugin.yml` use only `dependencies.bootstrap.<Name>.load` and `dependencies.server.<Name>.load` (`BEFORE` / `AFTER` / `OMIT`) plus `required` and `join-classpath` — Bukkit-style `depend`/`softdepend`/`loadbefore` are explicitly *not* used for ordering by Paper plugins.

Practical consequence for a plugin generator: a plugin targeting both Spigot and Paper should stay on `plugin.yml`; `paper-plugin.yml` narrows the target to Paper/forks and is still flagged experimental.
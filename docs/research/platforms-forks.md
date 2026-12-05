# Fact sheet: Paper forks (Folia, Pufferfish, Purpur, Leaf)

[English](./platforms-forks.md) | [Español](./platforms-forks.es.md)

*Compiled 2026-12-02. Every claim carries its source URL and access date "verified on 2026-12-02"; unverifiable items are marked UNVERIFIED.*

---

## 1. Folia

| Item | Value |
| --- | --- |
| Repo / branch | https://github.com/PaperMC/Folia — "Fork of Paper which adds regionised multithreading to the dedicated server"; `ver/26.3.x`, GPL-3.0, last push 2026-11-29 |
| gradle.properties | `group=dev.folia`, `mcVersion=26.3`, `apiVersion=26.3`, `channel=STABLE`, `paperRef=98df9e025…` |
| Tooling / **Java** | `io.papermc.paperweight.patcher` `2.0.0-beta.24`; **Java 25** (`JavaLanguageVersion.of(25)`, `options.release = 25`) |

Sources: https://api.github.com/repos/PaperMC/Folia , raw `ver/26.3.x` gradle.properties + build.gradle.kts (verified on 2026-12-02)

### 1.1 Does Folia reuse `paper-api`? — **YES**, three lines of evidence

1. **Its build patches Paper's `paper-api` tree.** The paperweight `patcher` upstream on Paper rewrites the API module: `patchDir("paperApi") { upstreamPath = "paper-api"; patchesDir = file("folia-api/paper-patches"); outputDir = file("paper-api") }`. Source: Folia `build.gradle.kts` (verified on 2026-12-02)
2. **`folia-api` ships on the same public repo as `paper-api`.** `https://repo.papermc.io/repository/maven-public/`; `dev.folia:folia-api`; live `<release>`/`<latest>` = **`26.3.build.30-stable`**; versions `1.19.4-R0.1-SNAPSHOT` … `1.21.11-R0.1-SNAPSHOT`, then `26.1.2.build.8-stable` … `26.3.build.30-stable`. Source: https://repo.papermc.io/repository/maven-public/dev/folia/folia-api/maven-metadata.xml (verified on 2026-12-02)
3. **The regionized API lives inside `paper-api`.** The `paper-api 26.3.build.258-stable` javadoc lists `io.papermc.paper.threadedregions` — *"API related to the regionized threading model used by Folia"* — and `io.papermc.paper.threadedregions.scheduler`; Paper's Folia guide hyperlinks `RegionScheduler` to the *Paper* javadoc. Folia's README dependency snippet: repo `https://repo.papermc.io/repository/maven-public/` + `dev.folia:folia-api:[26.3.build,)`, `<scope>provided</scope>`.
Sources: https://jd.papermc.io/paper/ , Folia README (verified on 2026-12-02)

### 1.2 The regionized threading model

Folia *"groups nearby loaded chunks to form an 'independent region'… Each independent region has its own tick loop… executed on a thread pool in parallel. There is no main thread anymore."* Source: Folia README (verified on 2026-12-02)

- **Independence rules** — a ticking region may not grow, owns a chunk buffer outside its perimeter, may not begin ticking if a neighbour ticks, and adjacent regions eventually merge; so *"a ticking region can ensure that only the current thread has write access to any data contained within the region."*
- **Per-region ticks** — "Current Tick" is per region; Game Time splits into *Redstone Time* (per region) and *Global Game Time* + daylight (global region, one always-20TPS task owning *"game rules, global game time, daylight time, console command handling, world border, weather"*).
- **Inter-region utilities** (NMS): `EntityScheduler`, `RegionizedTaskQueue`, global-region task queue, `RegionizedData`; the API exposes analogues *"but does not have a region-local data provider."* Thread contexts: entity/player commands run on the owning region, console commands on the global region; the async event modifier is deprecated.
Source: https://docs.papermc.io/folia/reference/overview (verified on 2026-12-02)

### 1.3 Scheduler API surface (all inside `paper-api`)

| API | Access | Documented contract |
| --- | --- | --- |
| `RegionScheduler` | `server.getRegionScheduler()` | *"by location to be executed on the region which owns the location"*; **"It is entirely inappropriate to use the region scheduler to schedule tasks for entities."** |
| `GlobalRegionScheduler` | `server.getGlobalRegionScheduler()` | *"tasks that will execute on the global region"* |
| `EntityScheduler` | `entity.getScheduler()` | *"Returns the task scheduler for this entity"* — follows it across regions |
| `AsyncScheduler` | `server.getAsyncScheduler()` | tasks independent of the tick process; plus `Bukkit#isOwnedByCurrentRegion` to *"test if the current ticking region owns positions/entities"* |

Sources: jd.papermc.io/paper/io/papermc/paper/threadedregions/scheduler/RegionScheduler.html , .../GlobalRegionScheduler.html , jd.papermc.io/paper/org/bukkit/entity/Entity.html (verified on 2026-12-02)

**On `RegionizedServer`:** no public class of that name — `jd.papermc.io/paper/io/papermc/paper/threadedregions/RegionizedServer.html` and `jd.papermc.io/folia/io/papermc/paper/threadedregions/RegionizedServer.html` both returned **HTTP 404**. The *concept* is documented (regions + one global region); the type name is **UNVERIFIED** as public API. (verified on 2026-12-02)

### 1.4 Why `BukkitScheduler` / `runTask` must not be assumed

Folia README, verbatim: *"There is no more main thread. I expect **every** single plugin that exists to require *some* level of modification to function in Folia"* and *"have your expectations for compatibility at 0."* Also: *"the regions tick in parallel, and not concurrently. They do not share data, they do not expect to share data, and sharing of data **will** cause data corruption."* Folia enforces this by refusing to load plugins not marked `folia-supported: true`. Source: Folia README (verified on 2026-12-02)

Paper's docs confirm the safe direction: *"If you use these schedulers when running Paper, they will be internally handled to provide the same functionality as if you were running Folia."* Paper's 26.3 changelog reinforces it — build 26.3-187 carries *"Remove advice on not using entity scheduler if not targeting Folia (#14384)"*.
Sources: docs.papermc.io/paper/dev/folia-support/ , fill.papermc.io/v3/projects/paper/versions/26.3/builds?channel=STABLE (verified on 2026-12-02)

### 1.5 Recommended adapter patterns

1. Never use `BukkitScheduler#runTask*` for world/entity mutation — use `RegionScheduler#execute(plugin, location, …)` / `run(plugin, world, chunkX, chunkZ, …)`, and `entity.getScheduler()` for anything about that entity (including teleports).
2. `GlobalRegionScheduler` for game rules, daylight/weather and `Server#dispatchCommand(Bukkit.getConsoleSender(), …)`; push blocking work to `AsyncScheduler`, hopping back to the owning region before touching world state.
3. Detect the platform: `ServerBuildInfo.buildInfo().isBrandCompatible(Key.key("papermc", "folia"))`, and declare `folia-supported: true` in `plugin.yml` / `paper-plugin.yml` or Folia will not load the plugin.
4. Replace `Entity#teleport` with `Entity#teleportAsync` — Folia README: *"This will NEVER UNDER ANY CIRCUMSTANCE come back."*
5. Treat plugin-owned data as shared — *"often a concurrent collection used carelessly will only hide threading issues"* — and avoid known-broken API: most portal / respawn / player-login API, **all scoreboard API**, world load/unload.

---

## 2. Pufferfish

| Item | Value |
| --- | --- |
| Repo / branch | https://github.com/pufferfish-gg/Pufferfish — "A high-performance fork of Paper designed for large servers"; branch `ver/1.21`, last push 2025-12-21 |
| Modules / coords | `pufferfish-api`, `pufferfish-server`; `group=gg.pufferfish.pufferfish`, `version=1.21.10-R0.1-SNAPSHOT` |
| Tooling / Java | `paperweight.patcher` `2.0.0-beta.19`; **Java 21** (`options.release.set(21)`) |
| **Public API artifact** | **None found** |

Sources: https://api.github.com/repos/pufferfish-gg/Pufferfish , raw gradle.properties / build.gradle.kts on `ver/1.21` (verified on 2026-12-02)

**Consumes the same `paper-api`? YES.** Same patcher pattern as Folia — `patchDir("paperApi") { upstreamPath = "paper-api"; patchesDir = file("pufferfish-api/paper-patches"); outputDir = file("paper-api") }` — plus `maven("https://repo.papermc.io/repository/maven-public/")` in every subproject, and `paperRef=2f7f139762…`.

**Paper API compatibility, verbatim from the README feature list:** *"Complete compatibility with any plugin compatible with Paper."*
Sources: Pufferfish `build.gradle.kts` + `gradle.properties` + README (`ver/1.21`) (verified on 2026-12-02)

**No published coordinates.** The README documents `./gradlew publishToMavenLocal`, and the root `build.gradle.kts` applies `maven-publish` with no publishing repository; `https://repo.papermc.io/repository/maven-public/gg/pufferfish/pufferfish/pufferfish-api/maven-metadata.xml` → **HTTP 404**. **Consequence for VibeMC: target `io.papermc.paper:paper-api`.**

---

## 3. Purpur

| Item | Value |
| --- | --- |
| Repo / branch | https://github.com/PurpurMC/Purpur — "drop-in replacement for Paper servers designed for configurability, and new fun and exciting gameplay features"; `ver/26.3`, last push 2026-11-28, MIT |
| Modules / coords | `purpur-api`, `purpur-server`, `purpur-checkstyle`, `test-plugin`; `org.purpurmc.purpur:purpur-api` @ `https://repo.purpurmc.org/snapshots` |
| Version range | `[26.2.build,)` (Maven) / `26.2.build.+` (Gradle), `<scope>provided</scope>`; live `<release>`/`<latest>` = **`26.3.build.2661-stable`** |

Sources: https://api.github.com/repos/PurpurMC/Purpur , https://raw.githubusercontent.com/PurpurMC/Purpur/ver/26.3/README.md , https://repo.purpurmc.org/snapshots/org/purpurmc/purpur/purpur-api/maven-metadata.xml (verified on 2026-12-02)

**`purpur-api` vs `paper-api` — the evidence line, verbatim, printed right after the README's dependency snippets:** *"Yes, this also includes all API provided by Paper, Spigot, and Bukkit."* JavaDocs at https://purpurmc.org/javadoc . Source: Purpur README (verified on 2026-12-02)

**Config.** Purpur's differentiator is configurability plus new gameplay features; it builds `purpur-api` and `purpur-server` separately (server-ready artifact via `./gradlew createPaperclipJar`) and documents a downloads API rooted at `https://api.purpurmc.org/v2/purpur`. An exact list of Purpur's own config files/key set — **UNVERIFIED**. Source: Purpur README (verified on 2026-12-02)

---

## 4. Leaf

| Item | Value |
| --- | --- |
| Repo / branch | https://github.com/Winds-Studio/Leaf — "A Paper fork focused on finding the balance between performance, vanilla mechanics, and stability"; `ver/26.3`, last push 2026-11-28 |
| API coords / Java | `cn.dreeam.leaf:leaf-api` @ `https://maven.leafmc.one/snapshots/`; version `26.3.local-SNAPSHOT` (live `<latest>`; `<release>` = `26.2.build.683-alpha`); **Java 25** |

Sources: https://api.github.com/repos/Winds-Studio/Leaf , https://raw.githubusercontent.com/Winds-Studio/Leaf/ver/26.3/README.md , https://maven.leafmc.one/snapshots/cn/dreeam/leaf/leaf-api/maven-metadata.xml (verified on 2026-12-02)

**Paper API compatibility, verbatim from the README:** *"**Based on Paper** for generic performance and flexible API"*; *"**Fully compatible** with Spigot and Paper plugins"*; *"More customized relying on features of **Purpur**"* (credits list Gale, Pufferfish, Purpur patch sources).

**"Soft fork"?** Leaf self-describes as *"a Paper fork"*; whether the community labels it a soft fork vs. a hard patch set is **UNVERIFIED** from official sources. It is licensed under *"various open source licenses from its upstream projects"* (LICENSE.md).

---

## 5. Summary: same `paper-api` artifact?

| Fork | Public API artifact | Coordinates | Reuses `paper-api`? | Evidence line |
| --- | --- | --- | --- | --- |
| **Folia** | Yes | `dev.folia:folia-api` @ repo.papermc.io | **YES** | `patchDir("paperApi") { upstreamPath = "paper-api" … outputDir = file("paper-api") }` |
| **Pufferfish** | No (local only) | `gg.pufferfish.pufferfish:pufferfish-api` — 404 on Paper's repo | **YES** | same `patchDir` pattern + "Complete compatibility with any plugin compatible with Paper" |
| **Purpur** | Yes | `org.purpurmc.purpur:purpur-api` @ repo.purpurmc.org | **YES** | "Yes, this also includes all API provided by Paper, Spigot, and Bukkit." |
| **Leaf** | Yes | `cn.dreeam.leaf:leaf-api` @ maven.leafmc.one | **YES** | "Based on Paper for generic performance and flexible API" + "Fully compatible with Spigot and Paper plugins" |

**Conclusion for a plugin generator:** all four forks are Paper-lineage with a Paper-superset API, so compiling against `io.papermc.paper:paper-api` yields a jar that loads on Paper, Folia, Pufferfish, Purpur and Leaf — two caveats: **Folia additionally requires regionized-threading-safe code and `folia-supported: true`**, and Pufferfish publishes no API artifact of its own.
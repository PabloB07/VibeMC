# VibeMC

[English](./README.md) | [Español](./README.es.md)

VibeMC is a configurable Minecraft plugin generator. This MVP includes a local
Rust CLI engine and an Electron desktop wizard. It validates project
configuration and compatibility, generates Java source plus Gradle Kotlin DSL
or Maven project files, and can build, inspect, and export the resulting
plugin project.
Generated projects can include a bound, permission-aware command system with
help, configuration reload, and tab completion; the optional PlaceholderAPI
hook is registered safely when that dependency is present.
The wizard supports single-module and API/plugin multi-module layouts for
Gradle and Maven, plus Paperweight NMS builds on releases with a verified Paper
or Folia dev bundle.

The desktop app and engine run locally. The desktop app can optionally sign in
with GitHub and request reviewable Java code proposals from NVIDIA through the
VibeMC API; generated projects remain local until the user explicitly applies
selected proposed files. Generated projects are the product; VibeMC is not a
code editor or IDE.

The cloud API is under `apps/api`: it is a separate Axum service with versioned
liveness/readiness routes, GitHub Device Flow authentication, session
management, and a bounded NVIDIA code-generation endpoint backed by PostgreSQL.
Project synchronization and administration are not implemented. See
[apps/api/README.md](./apps/api/README.md) for setup and required secrets.

## Requirements

- Rust 1.89 or newer for the local engine; Rust 1.94 or newer for `apps/api`.
- Node.js 22.12 or newer for the desktop app.
- Java 25 to build generated plugins with Gradle or Maven; generated Gradle
  projects can automatically download Java 21 when that toolchain is selected.
- Network access on the first build to resolve Minecraft and Java dependencies.

The Windows installer downloads Eclipse Temurin JDK 25, Gradle 9.9.3, and Maven
3.10.2 from their official distribution hosts, verifies their SHA-256/SHA-512
checksums, and configures `JAVA_HOME`, `PATH`, and the build-tool launchers for
the desktop app. An internet connection is required while installing and on
first build. On other platforms, install Java and the selected build tool or set
`JAVA_HOME`, `VIBEMC_GRADLE`, and/or `VIBEMC_MAVEN` to their paths. On Windows,
Gradle's `.bat` and Maven's `.cmd` launchers are run through `cmd.exe`; direct
`.exe` paths are launched without a shell. On Linux, Gradle can be installed and
checked with `bash scripts/install-toolchains.sh`.

## Run the desktop app

```sh
cargo build --manifest-path engine/rust/Cargo.toml -p vibemc
cd apps/desktop
npm install
npm run dev
```

`npm run dev` starts the Electron application and its Vite renderer. To view
the configuration wizard in a browser without engine actions, use
`npm run dev:web`. The Electron main process invokes the Rust CLI through a
fixed IPC allowlist; it does not expose Node.js to the renderer or accept
arbitrary command arguments. The desktop app keeps a local project history,
can reopen generated projects after restart, checks and repairs its Java,
Gradle, and Maven toolchain on Windows, and streams build output with
cancellation and log export. Project ZIPs include VibeMC recovery metadata.

On Linux, `npm run package:linux` builds the Rust release binary and creates an
AppImage. `npm run package:windows` cross-compiles the engine for Windows x64
and creates an unsigned NSIS installer; on Linux/WSL it requires the MinGW
cross-compiler and Wine. Set `VIBEMC_ENGINE_PATH` to an explicit CLI executable
when the engine is installed outside the workspace.

## Generate and build a plugin

```sh
cargo run --manifest-path engine/rust/Cargo.toml -- versions
cargo run --manifest-path engine/rust/Cargo.toml -- validate examples/sky-wars.paper.json
cargo run --manifest-path engine/rust/Cargo.toml -- generate examples/sky-wars.paper.json --out ./SkyWars
cargo run --manifest-path engine/rust/Cargo.toml -- build ./SkyWars
cargo run --manifest-path engine/rust/Cargo.toml -- export ./SkyWars --out ./SkyWars.zip
```

`build` selects Gradle or Maven from the generated build files, runs the
corresponding build without interpolating project paths, enforces a 20-minute
timeout, and verifies that an output JAR contains a plugin descriptor and
compiled Java classes. The JAR and logs are reported on success; failures
include captured build output.
`export` creates a ZIP of the project sources and build output, refuses to
overwrite existing files, rejects symlinks, and requires the destination to be
outside the project directory.

## Validation

```sh
cargo test --manifest-path engine/rust/Cargo.toml --workspace
cargo fmt --manifest-path engine/rust/Cargo.toml --all -- --check
cargo clippy --manifest-path engine/rust/Cargo.toml --workspace --all-targets -- -D warnings
bash scripts/e2e-build.sh
bash scripts/e2e-build.sh examples/sky-wars.maven.json
```

The end-to-end script leaves its generated project under a unique temporary
directory so the source and build output can be inspected afterward.
Maven-generated projects pin Surefire so their JUnit 5 tests are discovered
and executed during the build.

The desktop app's focused checks are:

```sh
cd apps/desktop
npm test
npm run test:engine-contract
npm run lint
npm run build
```

## Documentation

The research notes and their Spanish translations are indexed in
[docs/README.md](./docs/README.md).

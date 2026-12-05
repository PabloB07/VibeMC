# VibeMC

[English](./README.md) | [Español](./README.es.md)

VibeMC es un generador configurable de plugins para Minecraft. Este MVP incluye
un motor CLI local en Rust y un asistente de configuración de escritorio hecho
con Electron. Valida la configuración y compatibilidad del proyecto, genera
código Java y archivos de proyecto para Gradle Kotlin DSL o Maven, y puede
compilar, inspeccionar y exportar el proyecto del plugin resultante.
Los proyectos generados pueden incluir un sistema de comandos vinculado y
consciente de permisos, con ayuda, recarga de configuración y autocompletado;
el hook opcional de PlaceholderAPI se registra de forma segura cuando está
presente esa dependencia.
El asistente admite diseños de módulo único y de varios módulos API/plugin para
Gradle y Maven, además de compilaciones NMS con Paperweight en versiones que
tengan un dev bundle de Paper o Folia verificado.

La aplicación de escritorio y el motor se ejecutan localmente. La app puede
iniciar sesión opcionalmente con GitHub y solicitar a NVIDIA propuestas de
código Java revisables a través de la API de VibeMC; los proyectos generados
permanecen en el equipo hasta que el usuario aplica explícitamente los archivos
propuestos que seleccionó. El producto son los proyectos generados; VibeMC no
es un editor de código ni un IDE.

La API en la nube está en `apps/api`: es un servicio Axum independiente con
rutas versionadas de disponibilidad y estado, autenticación GitHub Device Flow,
gestión de sesiones y un endpoint acotado de generación de código con NVIDIA
respaldado por PostgreSQL. La sincronización y administración de proyectos aún
no están implementadas. Consulta la [documentación de la API](./apps/api/README.es.md)
para configurar el servicio y sus secretos.

## Requisitos

- Rust 1.89 o posterior para el motor local; Rust 1.94 o posterior para `apps/api`.
- Node.js 22.12 o posterior para la aplicación de escritorio.
- Java 25 para compilar plugins generados con Gradle o Maven; los proyectos
  Gradle pueden descargar Java 21 automáticamente cuando se selecciona ese toolchain.
- Acceso a Internet durante la primera compilación para resolver dependencias de
  Minecraft y Java.

El instalador de Windows descarga Eclipse Temurin JDK 25, Gradle 9.9.3 y Maven
3.10.2 desde sus distribuidores oficiales, verifica sus checksums SHA-256/SHA-512
y configura `JAVA_HOME`, `PATH` y los lanzadores de herramientas para la app.
Se necesita Internet durante la instalación y la primera compilación. En otras
plataformas, instala Java y la herramienta de build seleccionada o configura
`JAVA_HOME`, `VIBEMC_GRADLE` o `VIBEMC_MAVEN` con sus rutas. En Windows, los
lanzadores `.bat` de Gradle y `.cmd` de Maven se ejecutan mediante `cmd.exe`;
las rutas directas a `.exe` se ejecutan sin shell. En Linux, Gradle se puede
instalar y verificar con `bash scripts/install-toolchains.sh`.

## Ejecutar la aplicación de escritorio

```sh
cargo build --manifest-path engine/rust/Cargo.toml -p vibemc
cd apps/desktop
npm install
npm run dev
```

`npm run dev` inicia la aplicación Electron y su renderer de Vite. Para ver el
asistente de configuración en un navegador sin ejecutar acciones del motor, usa
`npm run dev:web`. El proceso principal de Electron invoca el CLI de Rust
mediante una lista fija de permisos IPC; no expone Node.js al renderer ni acepta
argumentos de comandos arbitrarios. La app mantiene un historial local de
proyectos, permite reabrir proyectos generados tras reiniciarla, comprueba y
repara Java, Gradle y Maven en Windows, y muestra la salida de compilación en
vivo, con cancelación y exportación de registros. Los ZIP de proyectos incluyen
metadatos de recuperación de VibeMC.

En Linux, `npm run package:linux` compila el binario Rust de release y crea un
AppImage. `npm run package:windows` compila de forma cruzada el motor para
Windows x64 y crea un instalador NSIS sin firmar; en Linux/WSL requiere el
compilador cruzado MinGW y Wine. Configura `VIBEMC_ENGINE_PATH` con la ruta
explícita al ejecutable del CLI si el motor está instalado fuera del workspace.

## Generar y compilar un plugin

```sh
cargo run --manifest-path engine/rust/Cargo.toml -- versions
cargo run --manifest-path engine/rust/Cargo.toml -- validate examples/sky-wars.paper.json
cargo run --manifest-path engine/rust/Cargo.toml -- generate examples/sky-wars.paper.json --out ./SkyWars
cargo run --manifest-path engine/rust/Cargo.toml -- build ./SkyWars
cargo run --manifest-path engine/rust/Cargo.toml -- export ./SkyWars --out ./SkyWars.zip
```

`build` detecta Gradle o Maven a partir de los archivos generados, ejecuta la
compilación correspondiente sin interpolar rutas del proyecto, aplica un límite
de 20 minutos y verifica que el JAR de salida contenga el descriptor del plugin
y clases Java compiladas. Si tiene éxito, muestra el JAR y los registros; si
falla, incluye la salida capturada de la compilación.
`export` crea un ZIP con las fuentes y la salida de compilación del proyecto,
no sobrescribe archivos existentes, rechaza enlaces simbólicos y exige que el
destino esté fuera del directorio del proyecto.

## Validación

```sh
cargo test --manifest-path engine/rust/Cargo.toml --workspace
cargo fmt --manifest-path engine/rust/Cargo.toml --all -- --check
cargo clippy --manifest-path engine/rust/Cargo.toml --workspace --all-targets -- -D warnings
bash scripts/e2e-build.sh
bash scripts/e2e-build.sh examples/sky-wars.maven.json
```

El script end-to-end deja el proyecto generado en un directorio temporal único
para poder inspeccionar las fuentes y la salida de compilación después.
Los proyectos generados con Maven fijan Surefire para que sus pruebas JUnit 5
se detecten y ejecuten durante la compilación.

Las comprobaciones específicas de la aplicación de escritorio son:

```sh
cd apps/desktop
npm test
npm run test:engine-contract
npm run lint
npm run build
```

## Documentación

Las notas de investigación y sus traducciones al español están en el
[índice de documentación](./docs/README.md).

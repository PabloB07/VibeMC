# VibeMC Desktop

[Español](./README.md) | [English](./README.en.md)

Aplicación Electron + React para configurar, generar y compilar plugins de
Minecraft localmente. La interfaz usa componentes shadcn/ui con Radix, Tailwind
CSS y el tema oscuro verde de VibeMC.

## Desarrollo

Desde este directorio:

```sh
npm install
npm run dev
```

Para validar la interfaz y sus pruebas:

```sh
npm run build
npm run lint
npm run test
```

Los componentes shadcn/ui están en `src/components/ui`. El alias `@/` apunta a
`src/` y `components.json` configura el CLI shadcn para añadir componentes.

El historial local permite reabrir proyectos generados, incluso si se movió su
carpeta. Desde el paso de resumen se pueden importar o exportar configuraciones,
revisar el entorno Java/Gradle/Maven, compilar o exportar el proyecto como ZIP.
La salida de las operaciones se muestra en vivo; las compilaciones cancelables
permiten guardar el registro para diagnosticar errores.

El wizard también permite generar una arquitectura de módulo único o
multi-módulo (API pública + plugin). NMS usa Paperweight Userdev y solo se puede
seleccionar con Gradle y una versión Paper/Folia que tenga dev bundle
verificado; para versiones anteriores a 26.1 se ejecuta `reobfJar`.
El selector de Minecraft lee los mínimos Java del registro y actualiza la
versión elegida cuando se cambia Java o plataforma. En Purpur, Leaf y Spigot,
cuando la plataforma no publica ese dato, usa el mínimo de la versión Minecraft
equivalente publicado por PaperMC y lo marca como inferido; el motor lo acepta
con una advertencia. Las versiones sin mínimo verificado ni inferible siguen
bloqueadas.

El panel de asistente permite iniciar sesión con GitHub mediante Device Flow y
solicitar propuestas de código a NVIDIA a través de la API de VibeMC. Configura
la URL de la API en el panel; los servidores remotos deben usar HTTPS. La API
requiere PostgreSQL y las variables `GITHUB_OAUTH_CLIENT_ID` y
`NVIDIA_API_KEY` (esta última solo en el servidor). Antes de enviar fuentes
Java y metadatos del proyecto, el usuario debe aceptar el consentimiento
explícito. Las propuestas se revisan y aplican por archivo seleccionado; no se
editan dependencias ni archivos de build.

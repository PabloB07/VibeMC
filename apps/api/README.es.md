# API de VibeMC

[English](./README.md) | [Español](./README.es.md)

La API en la nube es un servicio Rust independiente construido con Axum, Tokio
y SQLx. Esta elección sigue la investigación de frameworks del repositorio:
Laravel Rust existe, pero su primera beta es demasiado reciente para ser la base
de producción de autenticación y datos de usuario.

## Configuración local

La API requiere Rust 1.94 o posterior (versión mínima de Rust de SQLx 0.9).

1. Crea una base de datos PostgreSQL y un usuario.
2. Copia `.env.example` a `.env` y sustituye el `DATABASE_URL` de ejemplo.
3. Exporta en la shell las variables de ese archivo; el servicio no carga
   archivos dotenv automáticamente.
4. Ejecuta `cargo run --manifest-path apps/api/Cargo.toml`.

La API ejecuta las migraciones al iniciar. Mantén las credenciales reales fuera
del control de versiones y usa un gestor de secretos en entornos desplegados.

## Endpoints

- `GET /api/v1/health`: disponibilidad del proceso; no consulta PostgreSQL.
- `GET /api/v1/ready`: comprueba la conexión a PostgreSQL y responde `503` si
  la base de datos no está disponible. No revela detalles de conexión.
- `POST /api/v1/auth/github/device`: inicia GitHub Device Flow.
- `POST /api/v1/auth/github/poll`: consulta la autorización del dispositivo y
  devuelve una sesión de VibeMC cuando el usuario la aprueba; `202` significa
  que la aprobación todavía no se ha completado.
- `GET /api/v1/auth/me` y `POST /api/v1/auth/logout`: obtienen la cuenta actual
  y revocan su sesión de VibeMC; ambos requieren un token de sesión Bearer.
- `POST /api/v1/assistant/generate`: genera una propuesta de código con límites
  definidos y requiere un token de sesión Bearer.

Las migraciones crean usuarios internos, identidades de proveedores, sesiones
con tokens hasheados, tablas RBAC y contabilidad de solicitudes del asistente
por usuario. GitHub Device Flow proporciona OAuth para la app de escritorio sin
incrustar un secreto de cliente. Configura una GitHub OAuth App con Device Flow
habilitado y define `GITHUB_OAUTH_CLIENT_ID`; la API solo almacena direcciones
de correo de GitHub verificadas y nunca persiste el token de acceso de GitHub.

La ruta autenticada `POST /api/v1/assistant/generate` reenvía un contexto
acotado del proyecto a la API de chat completions NIM de NVIDIA, compatible con
OpenAI. Define `NVIDIA_API_KEY` en el servidor de la API (nunca en la app de
escritorio) y, opcionalmente, elige `NVIDIA_MODEL`. El modelo predeterminado es
`moonshotai/kimi-k3.1-pro`. Las solicitudes requieren una sesión de VibeMC y
están limitadas a 10 por usuario por minuto. Las ediciones generadas se
restringen al código fuente Java y a recursos; no se permiten cambios en
archivos de build ni dependencias.

Para el servicio local en WSL, guarda la clave en `apps/api/.env` y reinicia el
servicio con `sudo systemctl restart vibemc-api`. No pongas la clave en la app
de escritorio, `.env.example` ni mensajes de chat.

La app de escritorio usa `http://127.0.0.1:8080` de forma predeterminada;
define `VIBEMC_API_URL` o cambia la URL de API en la aplicación para usar una
API remota con HTTPS. Para acceso remoto, configura `API_BIND` con la interfaz
de red del despliegue y sitúa el servicio detrás de TLS. El inicio de sesión
con GitHub y el asistente no estarán disponibles hasta configurar la API,
PostgreSQL, el client ID de OAuth de GitHub y la clave de NVIDIA.

## Pruebas

```sh
cargo test --manifest-path apps/api/Cargo.toml
cargo fmt --manifest-path apps/api/Cargo.toml -- --check
```

Las pruebas HTTP y de validación de configuración no requieren base de datos.
La comprobación en vivo de disponibilidad y migraciones sí necesita una
instancia PostgreSQL configurada mediante `DATABASE_URL`.

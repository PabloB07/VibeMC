# VibeMC Desktop

[Español](./README.md) | [English](./README.en.md)

Electron + React desktop app for configuring, generating, and building
Minecraft plugins locally. The interface uses shadcn/ui components with Radix,
Tailwind CSS, and VibeMC's dark green theme.

## Development

From this directory:

```sh
npm install
npm run dev
```

To validate the interface and its tests:

```sh
npm run build
npm run lint
npm run test
```

The shadcn/ui components live in `src/components/ui`. The `@/` alias points to
`src/`, and `components.json` configures the shadcn CLI for adding components.

The local history lets you reopen generated projects, even if their folder has
moved. From the summary step, you can import or export configurations, inspect
the Java/Gradle/Maven environment, build the project, or export it as a ZIP.
Operation output is shown live; cancellable builds let you save the log for
troubleshooting.

The wizard can generate either a single-module or multi-module architecture
(public API + plugin). NMS uses Paperweight Userdev and is available only with
Gradle and a Paper/Folia version that has a verified dev bundle; `reobfJar` is
run for versions before 26.1.
The Minecraft selector reads Java minimums from the registry and updates the
selected version when Java or the platform changes. For Purpur, Leaf, and
Spigot, when the platform does not publish that value, the selector uses the
minimum for the equivalent Minecraft version published by PaperMC and marks it
as inferred; the engine accepts it with a warning. Versions with no verified
or inferable minimum remain blocked.

The assistant panel supports signing in with GitHub through Device Flow and
requesting code proposals from NVIDIA through the VibeMC API. Configure the API
URL in the panel; remote servers must use HTTPS. The API requires PostgreSQL
and the `GITHUB_OAUTH_CLIENT_ID` and `NVIDIA_API_KEY` variables (the latter
belongs on the server only). The user must explicitly consent before Java
sources and project metadata are sent. Proposals can be reviewed and applied
file by file; dependencies and build files are not edited.

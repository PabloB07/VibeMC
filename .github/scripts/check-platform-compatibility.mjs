import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const [buildSystem] = process.argv.slice(2);
const templates = {
  gradle: 'examples/sky-wars.paper.json',
  maven: 'examples/sky-wars.maven.json',
};
const smokePlatforms = new Set(['paper', 'folia']);
const appPlatforms = ['paper', 'folia', 'purpur', 'leaf', 'spigot'];
const minecraftVersion = '26.3';
const javaVersion = 25;

if (!Object.hasOwn(templates, buildSystem)) {
  throw new Error(`Unsupported validation build system: ${buildSystem}`);
}

const registry = JSON.parse(
  readFileSync(path.join(root, 'generator/compatibility/registry.json'), 'utf8'),
);
const isVerifiedSupportedRelease = (release) => release?.support_status === 'supported'
  && Number.isInteger(release.java_minimum)
  && typeof release.api_artifact?.group === 'string'
  && typeof release.api_artifact?.artifact === 'string'
  && typeof release.api_artifact?.version === 'string';
const executable = path.join(
  root,
  'engine/rust/target/debug',
  process.platform === 'win32' ? 'vibemc.exe' : 'vibemc',
);
const validationDirectory = path.join(root, '.ci', 'platform-validation');
mkdirSync(validationDirectory, { recursive: true });

for (const platformName of appPlatforms) {
  const platform = registry.platforms.find((entry) => entry.platform === platformName);
  const supportedReleases = platform?.releases.filter(isVerifiedSupportedRelease) ?? [];
  const release = platform?.releases.find((entry) => entry.minecraft_version === minecraftVersion);

  if (smokePlatforms.has(platformName)) {
    if (!supportedReleases.some((entry) => entry.minecraft_version === minecraftVersion)) {
      throw new Error(
        `${platformName} smoke coverage is stale: ${minecraftVersion} is no longer verified and supported`,
      );
    }
    continue;
  }
  if (supportedReleases.length > 0) {
    throw new Error(
      `${platformName} now has a verified supported release (${supportedReleases[0].minecraft_version}); add it to the smoke matrix`,
    );
  }

  const config = JSON.parse(readFileSync(path.join(root, templates[buildSystem]), 'utf8'));
  config.platform = platformName;
  config.minecraft_version = release?.minecraft_version
    ?? platform?.releases[0]?.minecraft_version
    ?? minecraftVersion;
  config.build = {
    ...config.build,
    system: buildSystem === 'gradle' ? 'gradle_kotlin_dsl' : 'maven',
    java_version: { kind: 'java25' },
  };
  const configPath = path.join(validationDirectory, `${platformName}-${buildSystem}.json`);
  writeFileSync(configPath, `${JSON.stringify(config, null, 2)}\n`);

  const result = spawnSync(executable, ['validate', configPath], { encoding: 'utf8' });
  if (result.error) throw result.error;
  const output = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  if (result.status === 0) {
    throw new Error(
      `${platformName} ${config.minecraft_version} passed engine validation but has no smoke matrix entry`,
    );
  }
  if (platformName === 'spigot' && !output.includes('java_minimum_unverified')) {
    throw new Error(`Spigot skip was not justified by the expected registry validation error:\n${output}`);
  }
  console.log(`Registry rejects ${platformName} ${config.minecraft_version}; skipping build smoke test.`);
}

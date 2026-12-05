import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const [platformName, buildSystem] = process.argv.slice(2);
const templates = {
  gradle: 'examples/sky-wars.paper.json',
  maven: 'examples/sky-wars.maven.json',
};
const supportedPlatforms = new Set(['paper', 'folia']);
const minecraftVersion = '26.3';
const javaVersion = 25;

if (!supportedPlatforms.has(platformName) || !Object.hasOwn(templates, buildSystem)) {
  throw new Error(`Unsupported smoke-test target: ${platformName}/${buildSystem}`);
}

const registry = JSON.parse(
  readFileSync(path.join(root, 'generator/compatibility/registry.json'), 'utf8'),
);
const platform = registry.platforms.find((entry) => entry.platform === platformName);
const release = platform?.releases.find((entry) => entry.minecraft_version === minecraftVersion);
if (
  release?.support_status !== 'supported'
  || release.java_minimum !== javaVersion
  || !release.api_artifact?.group
  || !release.api_artifact?.artifact
  || !release.api_artifact?.version
) {
  throw new Error(
    `Registry does not verify ${platformName} ${minecraftVersion} as supported on Java ${javaVersion}`,
  );
}

const config = JSON.parse(readFileSync(path.join(root, templates[buildSystem]), 'utf8'));
if (config.platform !== 'paper') {
  throw new Error(`Expected Paper template, got ${config.platform}`);
}

config.platform = platformName;
config.minecraft_version = minecraftVersion;
if (platformName === 'folia') config.components.scheduler_manager = true;
config.build = {
  ...config.build,
  system: buildSystem === 'gradle' ? 'gradle_kotlin_dsl' : 'maven',
  java_version: { kind: 'java25' },
};

const outputDirectory = path.join(root, '.ci');
mkdirSync(outputDirectory, { recursive: true });
writeFileSync(
  path.join(outputDirectory, `${platformName}-${buildSystem}.json`),
  `${JSON.stringify(config, null, 2)}\n`,
);
console.log(`Prepared ${buildSystem} smoke config: ${platformName} ${minecraftVersion}, Java ${javaVersion}`);

const assert = require('node:assert/strict');
const test = require('node:test');
const { getToolchainEnvironment } = require('./toolchain-env.cjs');

test('packaged Windows builds use the verified bundled tool launchers', () => {
  const env = getToolchainEnvironment({
    platform: 'win32',
    isPackaged: true,
    resourcesPath: 'C:\\Program Files\\VibeMC\\resources',
    env: { PATH: 'C:\\Windows\\System32' },
    existsSync: () => true,
  });

  assert.equal(
    env.VIBEMC_GRADLE,
    'C:\\Program Files\\VibeMC\\resources\\tools\\gradle-9.9.3\\bin\\gradle.bat',
  );
  assert.equal(
    env.VIBEMC_MAVEN,
    'C:\\Program Files\\VibeMC\\resources\\tools\\apache-maven-3.10.2\\bin\\mvn.cmd',
  );
  assert.equal(
    env.JAVA_HOME,
    'C:\\Program Files\\VibeMC\\resources\\tools\\temurin-25.0.5',
  );
  assert.equal(
    env.PATH,
    'C:\\Program Files\\VibeMC\\resources\\tools\\temurin-25.0.5\\bin;C:\\Windows\\System32',
  );
});

test('explicit tool and Java paths are preserved', () => {
  const configuredEnvironment = {
    VIBEMC_GRADLE: 'D:\\tools\\gradle.bat',
    VIBEMC_MAVEN: 'D:\\tools\\mvn.cmd',
    JAVA_HOME: 'D:\\Java\\jdk-21',
    PATH: 'C:\\Windows\\System32',
  };
  const configured = getToolchainEnvironment({
    platform: 'win32',
    isPackaged: true,
    resourcesPath: 'C:\\Program Files\\VibeMC\\resources',
    env: configuredEnvironment,
    existsSync: () => true,
  });
  assert.equal(configured.VIBEMC_GRADLE, configuredEnvironment.VIBEMC_GRADLE);
  assert.equal(configured.VIBEMC_MAVEN, configuredEnvironment.VIBEMC_MAVEN);
  assert.equal(configured.JAVA_HOME, configuredEnvironment.JAVA_HOME);
  assert.equal(
    configured.PATH,
    'D:\\Java\\jdk-21\\bin;C:\\Windows\\System32',
  );
});

test('development builds use existing configuration', () => {
  const development = getToolchainEnvironment({
    platform: 'win32',
    isPackaged: false,
    resourcesPath: 'C:\\Program Files\\VibeMC\\resources',
    env: { PATH: 'C:\\Windows\\System32' },
    existsSync: () => true,
  });
  assert.equal('VIBEMC_GRADLE' in development, false);
  assert.equal('VIBEMC_MAVEN' in development, false);
  assert.equal('JAVA_HOME' in development, false);
});

test('installed Windows tools are discovered from the per-user tools directory', () => {
  const toolDirectory = 'C:\\Users\\VibeMC\\tools';
  const installed = getToolchainEnvironment({
    platform: 'win32',
    isPackaged: false,
    toolsPath: 'C:\\Users\\VibeMC',
    env: { PATH: 'C:\\Windows\\System32' },
    existsSync: (candidate) => candidate.startsWith(toolDirectory),
  });

  assert.equal(installed.VIBEMC_GRADLE, `${toolDirectory}\\gradle-9.9.3\\bin\\gradle.bat`);
  assert.equal(installed.VIBEMC_MAVEN, `${toolDirectory}\\apache-maven-3.10.2\\bin\\mvn.cmd`);
  assert.equal(installed.JAVA_HOME, `${toolDirectory}\\temurin-25.0.5`);
});

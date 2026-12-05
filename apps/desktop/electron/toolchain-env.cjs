const fs = require('node:fs');
const path = require('node:path');

const gradleRelativePath = path.win32.join('tools', 'gradle-9.9.3', 'bin', 'gradle.bat');
const mavenRelativePath = path.win32.join('tools', 'apache-maven-3.10.2', 'bin', 'mvn.cmd');
const javaHomeRelativePath = path.win32.join('tools', 'temurin-25.0.5');

function getToolchainEnvironment({
  platform = process.platform,
  isPackaged = false,
  resourcesPath = '',
  toolsPath = '',
  env = process.env,
  existsSync = fs.existsSync,
} = {}) {
  const childEnvironment = { ...env };
  if (platform !== 'win32') return childEnvironment;

  const toolRoots = [
    toolsPath,
    isPackaged ? resourcesPath : '',
  ].filter(Boolean);
  if (!childEnvironment.VIBEMC_GRADLE) {
    const gradlePath = toolRoots
      .map((root) => path.win32.join(root, gradleRelativePath))
      .find((candidate) => existsSync(candidate));
    if (gradlePath) childEnvironment.VIBEMC_GRADLE = gradlePath;
  }
  if (!childEnvironment.VIBEMC_MAVEN) {
    const mavenPath = toolRoots
      .map((root) => path.win32.join(root, mavenRelativePath))
      .find((candidate) => existsSync(candidate));
    if (mavenPath) childEnvironment.VIBEMC_MAVEN = mavenPath;
  }

  if (!childEnvironment.JAVA_HOME) {
    const javaHome = toolRoots
      .map((root) => path.win32.join(root, javaHomeRelativePath))
      .find((candidate) => ['java.exe', 'javac.exe', 'jar.exe'].every((launcher) =>
        existsSync(path.win32.join(candidate, 'bin', launcher)),
      ));
    if (javaHome) childEnvironment.JAVA_HOME = javaHome;
  }

  if (childEnvironment.JAVA_HOME) {
    const javaHome = childEnvironment.JAVA_HOME;
    const hasJdk = ['java.exe', 'javac.exe', 'jar.exe'].every((launcher) =>
      existsSync(path.win32.join(javaHome, 'bin', launcher)),
    );
    if (!hasJdk) return childEnvironment;
    childEnvironment.JAVA_HOME = javaHome;
    const javaBin = path.win32.join(javaHome, 'bin');
    const pathEntries = (childEnvironment.PATH || '').split(path.win32.delimiter).filter(Boolean);
    if (!pathEntries.some((entry) => entry.toLowerCase() === javaBin.toLowerCase())) {
      childEnvironment.PATH = [javaBin, ...pathEntries].join(path.win32.delimiter);
    }
  }

  return childEnvironment;
}

module.exports = { getToolchainEnvironment };

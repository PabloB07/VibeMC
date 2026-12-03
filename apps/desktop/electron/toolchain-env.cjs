const fs = require('node:fs');
const path = require('node:path');

const gradleRelativePath = path.win32.join('tools', 'gradle-9.9.3', 'bin', 'gradle.bat');
const mavenRelativePath = path.win32.join('tools', 'apache-maven-3.10.2', 'bin', 'mvn.cmd');
const javaHomeRelativePath = path.win32.join('tools', 'temurin-25.0.5');

function getToolchainEnvironment({
  platform = process.platform,
  isPackaged = false,
  resourcesPath = '',
  env = process.env,
  existsSync = fs.existsSync,
} = {}) {
  const childEnvironment = { ...env };
  if (platform !== 'win32' || !isPackaged) return childEnvironment;

  const gradlePath = path.win32.join(resourcesPath, gradleRelativePath);
  const mavenPath = path.win32.join(resourcesPath, mavenRelativePath);
  if (!childEnvironment.VIBEMC_GRADLE && existsSync(gradlePath)) {
    childEnvironment.VIBEMC_GRADLE = gradlePath;
  }
  if (!childEnvironment.VIBEMC_MAVEN && existsSync(mavenPath)) {
    childEnvironment.VIBEMC_MAVEN = mavenPath;
  }

  const javaHome = childEnvironment.JAVA_HOME || path.win32.join(resourcesPath, javaHomeRelativePath);
  const jdkLaunchers = ['java.exe', 'javac.exe', 'jar.exe'];
  const hasJdk = jdkLaunchers.every((launcher) =>
    existsSync(path.win32.join(javaHome, 'bin', launcher)),
  );
  if (hasJdk) {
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

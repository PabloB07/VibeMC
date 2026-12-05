use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const BUILD_TIMEOUT: Duration = Duration::from_secs(20 * 60);
const MAX_LOG_BYTES: usize = 8 * 1024 * 1024;
type CapturedStream = io::Result<(Vec<u8>, bool)>;
type StreamReader = thread::JoinHandle<CapturedStream>;

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("no existe el directorio del proyecto: {0}")]
    ProjectNotFound(PathBuf),
    #[error("no se encontró build.gradle.kts ni pom.xml en {0}")]
    BuildFileNotFound(PathBuf),
    #[error(
        "el proyecto contiene a la vez build.gradle.kts y pom.xml; deja solo un sistema de build"
    )]
    AmbiguousBuildSystem,
    #[error("no se pudo iniciar {program}: {source}")]
    Start {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("el build excedió el límite de 20 minutos\n{logs}")]
    Timeout { logs: String },
    #[error("el build falló ({status})\n{logs}")]
    Failed { status: ExitStatus, logs: String },
    #[error("no se encontró un JAR en {0}")]
    JarNotFound(PathBuf),
    #[error("el JAR no pasó la verificación: {path}: {reason}")]
    InvalidJar { path: PathBuf, reason: String },
    #[error("error de E/S: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug)]
pub struct BuildReport {
    pub jar: PathBuf,
    pub duration: Duration,
    pub logs: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BuildSystem {
    Gradle,
    Maven,
}

fn detect_build_system(project: &Path) -> Result<BuildSystem, BuildError> {
    let gradle = project.join("build.gradle.kts").is_file();
    let maven = project.join("pom.xml").is_file();
    match (gradle, maven) {
        (true, true) => Err(BuildError::AmbiguousBuildSystem),
        (true, false) => Ok(BuildSystem::Gradle),
        (false, true) => Ok(BuildSystem::Maven),
        (false, false) => Err(BuildError::BuildFileNotFound(project.to_path_buf())),
    }
}

fn build_program(system: BuildSystem) -> (String, Vec<&'static str>, PathBuf) {
    match system {
        BuildSystem::Gradle => (
            std::env::var("VIBEMC_GRADLE").unwrap_or_else(|_| "gradle".to_owned()),
            vec!["--no-daemon", "build", "--stacktrace"],
            PathBuf::from("build"),
        ),
        BuildSystem::Maven => (
            std::env::var("VIBEMC_MAVEN").unwrap_or_else(|_| "mvn".to_owned()),
            vec!["--batch-mode", "package"],
            PathBuf::from("target"),
        ),
    }
}

fn command_invocation(program: &str, args: &[&str], windows: bool) -> (OsString, Vec<OsString>) {
    let extension = Path::new(program).extension().and_then(OsStr::to_str);
    let is_batch = extension.is_none_or(|extension| {
        extension.eq_ignore_ascii_case("bat") || extension.eq_ignore_ascii_case("cmd")
    });
    if windows && is_batch {
        let mut command_args = vec![
            OsString::from("/D"),
            OsString::from("/C"),
            OsString::from("call"),
            OsString::from(program),
        ];
        command_args.extend(args.iter().map(OsString::from));
        (OsString::from("cmd.exe"), command_args)
    } else {
        (
            OsString::from(program),
            args.iter().map(OsString::from).collect(),
        )
    }
}

fn read_bounded<R: Read>(mut reader: R) -> io::Result<(Vec<u8>, bool)> {
    let mut captured = Vec::new();
    let mut truncated = false;
    let mut buffer = [0; 8192];
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        let available = MAX_LOG_BYTES.saturating_sub(captured.len());
        let keep = available.min(count);
        captured.extend_from_slice(&buffer[..keep]);
        truncated |= keep < count;
    }
    Ok((captured, truncated))
}

fn capture(child: &mut Child) -> (StreamReader, StreamReader) {
    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");
    (
        thread::spawn(move || read_bounded(stdout)),
        thread::spawn(move || read_bounded(stderr)),
    )
}

fn captured_logs(stdout: StreamReader, stderr: StreamReader) -> Result<String, BuildError> {
    let (stdout, stdout_truncated) = stdout
        .join()
        .map_err(|_| io::Error::other("el lector de stdout terminó inesperadamente"))??;
    let (stderr, stderr_truncated) = stderr
        .join()
        .map_err(|_| io::Error::other("el lector de stderr terminó inesperadamente"))??;
    let mut logs = String::new();
    if !stdout.is_empty() {
        logs.push_str("stdout:\n");
        logs.push_str(&String::from_utf8_lossy(&stdout));
    }
    if !stderr.is_empty() {
        logs.push_str("\nstderr:\n");
        logs.push_str(&String::from_utf8_lossy(&stderr));
    }
    if stdout_truncated || stderr_truncated {
        logs.push_str("\n[logs truncados al límite de 8 MiB por stream]");
    }
    Ok(logs)
}

fn wait_with_timeout(child: &mut Child) -> Result<ExitStatus, BuildError> {
    let deadline = Instant::now() + BUILD_TIMEOUT;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            child.kill()?;
            let _ = child.wait();
            return Err(BuildError::Timeout {
                logs: String::new(),
            });
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn project_jar_candidates(project: &Path, system: BuildSystem) -> Result<Vec<PathBuf>, BuildError> {
    let output_roots = match system {
        BuildSystem::Gradle => [project.join("build"), project.join("modules/plugin/build")],
        BuildSystem::Maven => [
            project.join("target"),
            project.join("modules/plugin/target"),
        ],
    };
    let mut jars = Vec::new();
    for output_root in output_roots {
        match fs::symlink_metadata(&output_root) {
            Ok(metadata) if metadata.file_type().is_dir() => {
                collect_jar_candidates(&output_root, 0, &mut jars)?;
            }
            Ok(_) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(BuildError::Io(error)),
        }
    }
    sort_jar_candidates(&mut jars);
    if jars.is_empty() {
        let expected = match system {
            BuildSystem::Gradle => project.join("build"),
            BuildSystem::Maven => project.join("target"),
        };
        return Err(BuildError::JarNotFound(expected));
    }
    Ok(jars)
}

fn sort_jar_candidates(jars: &mut [PathBuf]) {
    jars.sort_by_key(|path| {
        let name = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
        if name.ends_with("-reobf.jar") {
            0
        } else if name.ends_with("-dev.jar") {
            2
        } else {
            1
        }
    });
}

fn collect_jar_candidates(
    directory: &Path,
    depth: usize,
    jars: &mut Vec<PathBuf>,
) -> Result<(), BuildError> {
    let entries = fs::read_dir(directory).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound && depth == 0 {
            BuildError::JarNotFound(directory.to_path_buf())
        } else {
            BuildError::Io(error)
        }
    })?;
    for entry in entries {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();
        if file_type.is_dir() && depth < 8 {
            collect_jar_candidates(&path, depth + 1, jars)?;
        } else if file_type.is_file() && is_plugin_jar_candidate(&path) {
            jars.push(path);
        }
    }
    Ok(())
}

fn is_plugin_jar_candidate(path: &Path) -> bool {
    path.extension() == Some(OsStr::new("jar"))
        && path
            .file_name()
            .and_then(OsStr::to_str)
            .map(|name| {
                !name.starts_with("original-")
                    && !name.ends_with("-sources.jar")
                    && !name.ends_with("-javadoc.jar")
            })
            .unwrap_or(false)
}

fn verify_jar(jar: &Path) -> Result<(), BuildError> {
    let output = Command::new("jar")
        .arg("tf")
        .arg(jar)
        .output()
        .map_err(|source| BuildError::Start {
            program: "jar".to_owned(),
            source,
        })?;
    if !output.status.success() {
        return Err(BuildError::InvalidJar {
            path: jar.to_path_buf(),
            reason: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    let entries = String::from_utf8_lossy(&output.stdout);
    if !entries
        .lines()
        .any(|line| matches!(line, "plugin.yml" | "paper-plugin.yml"))
    {
        return Err(BuildError::InvalidJar {
            path: jar.to_path_buf(),
            reason: "falta plugin.yml o paper-plugin.yml".to_owned(),
        });
    }
    if !entries.lines().any(|line| line.ends_with(".class")) {
        return Err(BuildError::InvalidJar {
            path: jar.to_path_buf(),
            reason: "no contiene clases compiladas".to_owned(),
        });
    }
    Ok(())
}

pub fn build_project(project: &Path) -> Result<BuildReport, BuildError> {
    if !project.is_dir() {
        return Err(BuildError::ProjectNotFound(project.to_path_buf()));
    }
    let system = detect_build_system(project)?;
    let (program, args, output_dir) = build_program(system);
    let (launcher, launcher_args) = command_invocation(&program, &args, cfg!(windows));
    let mut child = Command::new(launcher)
        .args(launcher_args)
        .current_dir(project)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| BuildError::Start {
            program: program.clone(),
            source,
        })?;
    let started = Instant::now();
    let (stdout, stderr) = capture(&mut child);
    let status = wait_with_timeout(&mut child);
    let logs = captured_logs(stdout, stderr)?;
    let status = status.map_err(|error| match error {
        BuildError::Timeout { .. } => BuildError::Timeout { logs: logs.clone() },
        other => other,
    })?;
    if !status.success() {
        return Err(BuildError::Failed { status, logs });
    }

    let output_dir = project.join(output_dir);
    let jars = project_jar_candidates(project, system)?;
    let mut verified_jar = None;
    let mut verification_error = None;
    for candidate in jars {
        match verify_jar(&candidate) {
            Ok(()) => {
                verified_jar = Some(candidate);
                break;
            }
            Err(error) => verification_error = Some(error),
        }
    }
    let jar = verified_jar.ok_or_else(|| {
        verification_error.unwrap_or_else(|| BuildError::InvalidJar {
            path: output_dir,
            reason: "ningún JAR contiene el descriptor y clases compiladas esperados".to_owned(),
        })
    })?;

    Ok(BuildReport {
        jar,
        duration: started.elapsed(),
        logs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn detects_gradle_and_maven_projects() {
        let gradle = TempDir::new().unwrap();
        fs::write(gradle.path().join("build.gradle.kts"), "").unwrap();
        assert_eq!(
            detect_build_system(gradle.path()).unwrap(),
            BuildSystem::Gradle
        );

        let maven = TempDir::new().unwrap();
        fs::write(maven.path().join("pom.xml"), "").unwrap();
        assert_eq!(
            detect_build_system(maven.path()).unwrap(),
            BuildSystem::Maven
        );
    }

    #[test]
    fn refuses_ambiguous_or_missing_build_files() {
        let empty = TempDir::new().unwrap();
        assert!(matches!(
            detect_build_system(empty.path()),
            Err(BuildError::BuildFileNotFound(_))
        ));

        fs::write(empty.path().join("build.gradle.kts"), "").unwrap();
        fs::write(empty.path().join("pom.xml"), "").unwrap();
        assert!(matches!(
            detect_build_system(empty.path()),
            Err(BuildError::AmbiguousBuildSystem)
        ));
    }

    #[test]
    fn windows_batch_tools_run_through_cmd_but_executables_do_not() {
        let (launcher, args) = command_invocation("gradle", &["--no-daemon", "build"], true);
        assert_eq!(launcher, OsString::from("cmd.exe"));
        assert_eq!(
            args,
            vec![
                OsString::from("/D"),
                OsString::from("/C"),
                OsString::from("call"),
                OsString::from("gradle"),
                OsString::from("--no-daemon"),
                OsString::from("build"),
            ]
        );

        let (launcher, args) = command_invocation(
            r"C:\Program Files\Gradle\bin\gradle.bat",
            &["--no-daemon", "build"],
            true,
        );
        assert_eq!(launcher, OsString::from("cmd.exe"));
        assert_eq!(
            args[3],
            OsString::from(r"C:\Program Files\Gradle\bin\gradle.bat")
        );

        let (launcher, args) =
            command_invocation(r"C:\Gradle\bin\gradle.exe", &["--no-daemon", "build"], true);
        assert_eq!(launcher, OsString::from(r"C:\Gradle\bin\gradle.exe"));
        assert_eq!(
            args,
            vec![OsString::from("--no-daemon"), OsString::from("build")]
        );
    }

    #[test]
    fn ignores_source_and_javadoc_archives() {
        let project = TempDir::new().unwrap();
        let output = project.path().join("build/libs");
        fs::create_dir_all(&output).unwrap();
        fs::write(output.join("plugin-sources.jar"), []).unwrap();
        fs::write(output.join("plugin-javadoc.jar"), []).unwrap();
        fs::write(output.join("plugin.jar"), []).unwrap();
        assert_eq!(
            project_jar_candidates(project.path(), BuildSystem::Gradle).unwrap(),
            vec![output.join("plugin.jar")]
        );
    }

    #[test]
    fn finds_plugin_jars_in_nested_modules_and_prioritizes_reobfuscated_output() {
        let output = TempDir::new().unwrap();
        let api = output.path().join("modules/api/build/libs");
        let plugin = output.path().join("modules/plugin/build/libs");
        fs::create_dir_all(&api).unwrap();
        fs::create_dir_all(&plugin).unwrap();
        fs::write(api.join("api-1.0.jar"), []).unwrap();
        fs::write(plugin.join("plugin-1.0.jar"), []).unwrap();
        fs::write(plugin.join("plugin-1.0-dev.jar"), []).unwrap();
        fs::write(plugin.join("plugin-1.0-reobf.jar"), []).unwrap();

        let jars = project_jar_candidates(output.path(), BuildSystem::Gradle).unwrap();
        assert_eq!(
            jars[0],
            plugin.join("plugin-1.0-reobf.jar"),
            "Paperweight reobfuscated output should be considered first"
        );
        assert_eq!(jars.len(), 3);
    }

    #[test]
    fn searches_the_plugin_module_output_directory() {
        let project = TempDir::new().unwrap();
        let plugin_output = project.path().join("modules/plugin/build/libs");
        fs::create_dir_all(&plugin_output).unwrap();
        fs::write(plugin_output.join("plugin-1.0.jar"), []).unwrap();

        assert_eq!(
            project_jar_candidates(project.path(), BuildSystem::Gradle).unwrap(),
            vec![plugin_output.join("plugin-1.0.jar")]
        );
    }
}

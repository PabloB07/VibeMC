use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use tempfile::NamedTempFile;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("no existe el directorio del proyecto: {0}")]
    ProjectNotFound(PathBuf),
    #[error("la ruta de salida no es un archivo ZIP: {0}")]
    InvalidDestination(PathBuf),
    #[error("la carpeta de salida no existe: {0}")]
    DestinationParentNotFound(PathBuf),
    #[error("no se sobrescribe un archivo existente: {0}")]
    DestinationExists(PathBuf),
    #[error("el ZIP debe guardarse fuera del proyecto: {0}")]
    DestinationInsideProject(PathBuf),
    #[error("no se pueden exportar enlaces simbólicos ni archivos especiales: {0}")]
    UnsafeEntry(PathBuf),
    #[error("ruta no representable en el formato ZIP: {0}")]
    InvalidEntryPath(PathBuf),
    #[error("error de E/S: {0}")]
    Io(#[from] io::Error),
    #[error("error al crear ZIP: {0}")]
    Zip(#[from] zip::result::ZipError),
}

#[derive(Debug)]
pub struct ExportReport {
    pub archive: PathBuf,
    pub files: usize,
}

fn collect_files(
    root: &Path,
    directory: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), ExportError> {
    let mut entries = fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort();
    for path in entries {
        let metadata = fs::symlink_metadata(&path)?;
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            return Err(ExportError::UnsafeEntry(path));
        }
        if metadata.is_dir() {
            collect_files(root, &path, files)?;
        } else if metadata.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| ExportError::InvalidEntryPath(path.clone()))?;
            if relative
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
            {
                return Err(ExportError::InvalidEntryPath(path));
            }
            files.push(path);
        } else {
            return Err(ExportError::UnsafeEntry(path));
        }
    }
    Ok(())
}

fn zip_entry_path(root: &Path, file: &Path) -> Result<String, ExportError> {
    let relative = file
        .strip_prefix(root)
        .map_err(|_| ExportError::InvalidEntryPath(file.to_path_buf()))?;
    let path = relative
        .to_str()
        .ok_or_else(|| ExportError::InvalidEntryPath(file.to_path_buf()))?
        .replace('\\', "/");
    if path.is_empty() || path.starts_with('/') || path.split('/').any(|part| part == "..") {
        return Err(ExportError::InvalidEntryPath(file.to_path_buf()));
    }
    Ok(path)
}

pub fn export_project(project: &Path, destination: &Path) -> Result<ExportReport, ExportError> {
    let root = project.canonicalize().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            ExportError::ProjectNotFound(project.to_path_buf())
        } else {
            ExportError::Io(error)
        }
    })?;
    if !root.is_dir() {
        return Err(ExportError::ProjectNotFound(project.to_path_buf()));
    }

    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent_metadata = fs::metadata(parent).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            ExportError::DestinationParentNotFound(parent.to_path_buf())
        } else {
            ExportError::Io(error)
        }
    })?;
    if !parent_metadata.is_dir() {
        return Err(ExportError::InvalidDestination(parent.to_path_buf()));
    }
    let filename = destination
        .file_name()
        .filter(|name| *name != OsStr::new("") && name.to_str().is_some())
        .ok_or_else(|| ExportError::InvalidDestination(destination.to_path_buf()))?;
    let absolute_destination = parent.canonicalize()?.join(filename);
    if absolute_destination.starts_with(&root) {
        return Err(ExportError::DestinationInsideProject(absolute_destination));
    }
    if absolute_destination.extension() != Some(OsStr::new("zip")) {
        return Err(ExportError::InvalidDestination(absolute_destination));
    }
    match fs::symlink_metadata(&absolute_destination) {
        Ok(_) => return Err(ExportError::DestinationExists(absolute_destination)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(ExportError::Io(error)),
    }

    let mut files = Vec::new();
    collect_files(&root, &root, &mut files)?;
    let temporary = NamedTempFile::new_in(parent)?;
    let mut archive = ZipWriter::new(temporary.as_file().try_clone()?);
    for file in &files {
        let entry = zip_entry_path(&root, file)?;
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        #[cfg(unix)]
        let options = {
            use std::os::unix::fs::PermissionsExt;
            options.unix_permissions(fs::metadata(file)?.permissions().mode() & 0o777)
        };
        archive.start_file(entry, options)?;
        let mut input = fs::File::open(file)?;
        io::copy(&mut input, &mut archive)?;
    }
    archive.finish()?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(&absolute_destination)
        .map_err(|error| ExportError::Io(error.error))?;

    Ok(ExportReport {
        archive: absolute_destination,
        files: files.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use tempfile::TempDir;
    use zip::ZipArchive;

    #[test]
    fn exports_project_files_to_a_zip() {
        let project = TempDir::new().unwrap();
        let output = TempDir::new().unwrap();
        fs::create_dir_all(project.path().join("src/main")).unwrap();
        fs::write(project.path().join("README.md"), "project").unwrap();
        fs::write(
            project.path().join(".vibemc-project.json"),
            r#"{"version":1,"projectId":"14703dfa-ec6e-48da-945c-0f5a803b59a9"}"#,
        )
        .unwrap();
        fs::write(
            project.path().join("src/main/Plugin.java"),
            "class Plugin {}",
        )
        .unwrap();
        let destination = output.path().join("project.zip");

        let report = export_project(project.path(), &destination).unwrap();
        assert_eq!(report.files, 3);
        assert_eq!(report.archive, destination.canonicalize().unwrap());

        let file = fs::File::open(&destination).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let mut source = String::new();
        archive
            .by_name("src/main/Plugin.java")
            .unwrap()
            .read_to_string(&mut source)
            .unwrap();
        assert_eq!(source, "class Plugin {}");
        assert!(archive.by_name(".vibemc-project.json").is_ok());
    }

    #[test]
    fn refuses_export_inside_project_or_overwriting_files() {
        let project = TempDir::new().unwrap();
        fs::write(project.path().join("README.md"), "project").unwrap();

        assert!(matches!(
            export_project(project.path(), &project.path().join("project.zip")),
            Err(ExportError::DestinationInsideProject(_))
        ));
        let output = TempDir::new().unwrap();
        let destination = output.path().join("existing.zip");
        fs::write(&destination, "keep").unwrap();
        assert!(matches!(
            export_project(project.path(), &destination),
            Err(ExportError::DestinationExists(_))
        ));
        assert_eq!(fs::read_to_string(destination).unwrap(), "keep");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_to_follow_project_symlinks() {
        use std::os::unix::fs::symlink;

        let project = TempDir::new().unwrap();
        let output = TempDir::new().unwrap();
        let outside = output.path().join("outside.txt");
        fs::write(&outside, "outside").unwrap();
        symlink(&outside, project.path().join("link.txt")).unwrap();

        assert!(matches!(
            export_project(project.path(), &output.path().join("project.zip")),
            Err(ExportError::UnsafeEntry(_))
        ));
    }
}

use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

use directories::ProjectDirs;

const HOME_ENV: &str = "JOT_HOME";

/// Returns jot's data directory, creating it if missing. `JOT_HOME` overrides the OS default.
pub fn data_dir() -> io::Result<PathBuf> {
    ensure(resolve(std::env::var_os(HOME_ENV))?)
}

fn ensure(dir: PathBuf) -> io::Result<PathBuf> {
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn resolve(override_dir: Option<OsString>) -> io::Result<PathBuf> {
    if let Some(dir) = override_dir.filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    ProjectDirs::from("", "", "jot")
        .map(|dirs| dirs.data_dir().to_path_buf())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "could not determine home directory",
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_is_used_verbatim() {
        let dir = resolve(Some("/tmp/custom-jot".into())).unwrap();
        assert_eq!(dir, PathBuf::from("/tmp/custom-jot"));
    }

    #[test]
    fn empty_override_falls_back_to_os_default() {
        let dir = resolve(Some(OsString::new())).unwrap();
        assert_eq!(dir.file_name().unwrap(), "jot");
    }

    #[test]
    fn ensure_creates_missing_nested_dir() {
        let base = std::env::temp_dir().join(format!("jot-test-{}", std::process::id()));
        let dir = base.join("a/b");
        assert!(!dir.exists());
        assert_eq!(ensure(dir.clone()).unwrap(), dir);
        assert!(dir.is_dir());
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn default_is_in_os_data_dir() {
        let dir = resolve(None).unwrap();
        assert_eq!(dir.file_name().unwrap(), "jot");
        #[cfg(target_os = "macos")]
        assert!(dir.ends_with("Library/Application Support/jot"));
        #[cfg(target_os = "linux")]
        assert!(dir.ends_with(".local/share/jot") || std::env::var_os("XDG_DATA_HOME").is_some());
    }
}

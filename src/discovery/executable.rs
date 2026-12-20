//! Resolve executable files in working-directory and PATH order.
use std::path::{Path, PathBuf};

pub fn resolve(program: &str, cwd: &Path, search: &[PathBuf]) -> Option<PathBuf> {
    if program.contains('/') {
        return Some(cwd.join(program)).filter(|p| is_executable(p));
    }
    search
        .iter()
        .map(|p| cwd.join(p).join(program))
        .find(|p| is_executable(p))
}
pub fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}

use std::path::{Path, PathBuf};

/// Discover all .py scripts in the given directory, sorted alphabetically.
pub fn discover_scripts(scripts_dir: &Path) -> Vec<PathBuf> {
    if !scripts_dir.is_dir() {
        log::warn!("Scripts directory does not exist: {}", scripts_dir.display());
        return Vec::new();
    }
    let mut scripts = Vec::new();
    collect_py_files(scripts_dir, &mut scripts);
    scripts.sort();
    scripts
}

fn collect_py_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let read_dir = match std::fs::read_dir(dir) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("Failed to read scripts directory {}: {}", dir.display(), e);
            return;
        }
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_py_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("py") {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn discover_scripts_finds_py_files() {
        let dir = std::env::temp_dir().join("virelai_loader_test_discover");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("b_handler.py"), "# b").unwrap();
        fs::write(dir.join("a_handler.py"), "# a").unwrap();
        fs::write(dir.join("readme.txt"), "not a script").unwrap();

        let scripts = discover_scripts(&dir);
        assert_eq!(scripts.len(), 2);
        // Alphabetical order
        assert!(scripts[0].to_string_lossy().contains("a_handler"));
        assert!(scripts[1].to_string_lossy().contains("b_handler"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn discover_scripts_missing_dir() {
        let scripts = discover_scripts(Path::new("/nonexistent/scripts"));
        assert!(scripts.is_empty());
    }
}

use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

fn is_with_prefix(entry: &DirEntry, prefix: &str) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.starts_with(prefix))
        .unwrap_or(false)
}

pub fn filter_by_prefix(path: PathBuf, prefix: String) -> Vec<PathBuf> {
    let mut files = vec![];
    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        // Entry files are "{index}-{slug}.md", but nothing stopped a directory of
        // the same shape from matching. Callers take the first hit and read it as
        // a file, so a directory named "0001-something" surfaced as a confusing
        // IO error instead of a missing entry.
        if entry.file_type().is_file() && is_with_prefix(&entry, &prefix) {
            files.push(entry.into_path());
        }
    }
    files
}

pub fn type_from_md_path(buf: &Path) -> Option<String> {
    let mut ancestors = buf.ancestors();
    ancestors.next()?;
    let typ = ancestors.next()?.file_name()?;
    let str = typ.to_str()?.to_string();
    Some(str)
}

#[cfg(test)]
mod tests {
    use crate::helper::file_filter::{filter_by_prefix, type_from_md_path};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn type_from() {
        let buf = PathBuf::from("examples")
            .join("todo")
            .join("0001-time-support.md");

        let typ = type_from_md_path(&buf).unwrap();
        assert_eq!(typ, "todo".to_string());
    }

    #[test]
    fn only_files_are_returned() {
        let root = std::env::temp_dir().join("quake_filter_by_prefix_test");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("0001-a-directory")).unwrap();
        fs::create_dir_all(root.join("0002-nested")).unwrap();
        fs::write(root.join("0001-a-directory").join("inner.md"), "x").unwrap();
        fs::write(root.join("0002-real-entry.md"), "y").unwrap();
        fs::write(root.join("0003-also-real.md"), "z").unwrap();

        let found = filter_by_prefix(root.clone(), "0002-".to_string());
        let names: Vec<String> = found
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["0002-real-entry.md".to_string()]);

        // a directory alone must not be reported as a hit
        let found = filter_by_prefix(root.clone(), "0001-".to_string());
        assert!(found.is_empty());

        // and the walk still descends into subdirectories - only directories
        // themselves are excluded, not their contents
        let found = filter_by_prefix(root, "inner".to_string());
        let names: Vec<String> = found
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["inner.md".to_string()]);

        let _ = fs::remove_dir_all(std::env::temp_dir().join("quake_filter_by_prefix_test"));
    }
}
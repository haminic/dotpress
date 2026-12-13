use std::fs::copy as fs_copy;
use std::fs::create_dir_all;
use std::fs::read_dir;
use std::fs::rename as fs_rename;
use std::os::unix::fs::symlink as fs_symlink;
use std::path::absolute;
use std::path::{Path, PathBuf};

use anyhow::Context;

/// Strips the `base` prefix from `path`. Returns an error if the prefix is absent.
pub fn get_relative_path(path: &Path, base: &Path) -> anyhow::Result<PathBuf> {
    let Ok(rel_path) = path.strip_prefix(&base) else {
        anyhow::bail!(
            "Failed to resolve the path of {} relative to {}.",
            path.display(),
            base.display()
        )
    };

    Ok(rel_path.to_path_buf())
}

/// Copies a file or directory from `base` to the same relative path in `repo`.
pub fn copy_to_repo(rel_path: &Path, base: &Path, repo: &Path) -> anyhow::Result<()> {
    let base = absolute(base)?;
    let repo = absolute(repo)?;
    let base_path = base.join(rel_path);
    let repo_path = repo.join(rel_path);

    copy(&base_path, &repo_path)?;
    Ok(())
}

/// Moves a file or directory from `base` into `repo` and symlinks the old path to it.
pub fn cast_to_repo(rel_path: &Path, base: &Path, repo: &Path) -> anyhow::Result<()> {
    let base = absolute(base)?;
    let repo = absolute(repo)?;
    let base_path = base.join(rel_path);
    let repo_path = repo.join(rel_path);

    if !base_path.is_file() && !base_path.is_dir() {
        anyhow::bail!("Can only cast paths of type file or directory.")
    }

    rename(&base_path, &repo_path)?;
    symlink(&repo_path, &base_path)?;
    Ok(())
}

/// Copies `src` to `dst` unless `try_exists` confirms that `dst` exists.
fn safe_copy(src: &Path, dst: &Path) -> anyhow::Result<()> {
    match dst.try_exists() {
        Ok(true) => Err(anyhow::anyhow!(
            "Failed to copy to {} because path exists.",
            dst.display()
        )),
        Ok(false) | Err(_) => copy(src, dst)
            .with_context(|| format!("Failed to copy {} to {}.", src.display(), dst.display())),
    }
}

/// Copies a file or recursively copies a directory tree, creating directories as needed.
fn copy(src: &Path, dst: &Path) -> anyhow::Result<()> {
    if src.is_dir() {
        create_dir_all(dst)?;
        for entry in read_dir(src)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());

            if file_type.is_dir() {
                copy(&src_path, &dst_path)?;
            } else if file_type.is_file() {
                fs_copy(&src_path, &dst_path)?;
            }
        }
    } else {
        if let Some(parent) = dst.parent() {
            create_dir_all(parent)?;
        }
        fs_copy(src, dst)?;
    }
    Ok(())
}

/// Moves `src` to `dst` unless `try_exists` confirms that `dst` exists.
fn safe_rename(src: &Path, dst: &Path) -> anyhow::Result<()> {
    match dst.try_exists() {
        Ok(true) => Err(anyhow::anyhow!(
            "Failed to move to {} because path exists.",
            dst.display()
        )),
        Ok(false) | Err(_) => rename(src, dst).with_context(|| {
            format!(
                "Failed to move from {} to {}.",
                src.display(),
                dst.display()
            )
        }),
    }
}

/// Creates the destination's parent directories and renames `src` to `dst`.
fn rename(src: &Path, dst: &Path) -> anyhow::Result<()> {
    if let Some(parent) = dst.parent() {
        create_dir_all(parent)?;
    }

    fs_rename(src, dst)?;
    Ok(())
}

/// Creates a Unix symlink at `link` pointing to `original`.
fn symlink(original: &Path, link: &Path) -> anyhow::Result<()> {
    fs_symlink(original, link).with_context(|| {
        format!(
            "Failed to symlink {} -> {}.",
            link.display(),
            original.display()
        )
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    // Checks that paths with the base prefix become relative and other paths are rejected.
    #[test]
    fn test_get_relative_path() {
        let base = Path::new("/home/user/base");
        let path = Path::new("/home/user/base/sub/file.txt");

        let result = get_relative_path(path, base).unwrap();
        assert_eq!(result, PathBuf::from("sub/file.txt"));

        let invalid_path = Path::new("/other/dir/file.txt");
        assert!(get_relative_path(invalid_path, base).is_err());
    }

    // Checks that the copy preserves the source and writes its contents to the matching repo path.
    #[test]
    fn test_copy_to_repo() -> anyhow::Result<()> {
        let dir = tempdir()?;
        let base = dir.path().join("base");
        let repo = dir.path().join("repo");
        fs::create_dir_all(&base)?;
        fs::create_dir_all(&repo)?;

        let file_rel_path = PathBuf::from("sub/file.txt");
        let file_path = base.join(&file_rel_path);
        fs::create_dir_all(file_path.parent().unwrap())?;
        fs::write(&file_path, "copy test")?;

        copy_to_repo(&file_rel_path, &base, &repo)?;

        // Original file should still exist
        assert!(file_path.exists());
        // Parallel path in repo should have the copied content
        let repo_file = repo.join(&file_rel_path);
        assert_eq!(fs::read_to_string(repo_file)?, "copy test");

        Ok(())
    }

    // Checks that casting preserves the file contents in the repo and leaves a symlink behind.
    #[test]
    fn test_cast_to_repo() -> anyhow::Result<()> {
        let dir = tempdir()?;
        let base = dir.path().join("base");
        let repo = dir.path().join("repo");
        fs::create_dir_all(&base)?;
        fs::create_dir_all(&repo)?;

        let file_rel_path = PathBuf::from("sub/file.txt");
        let file_path = base.join(&file_rel_path);
        fs::create_dir_all(file_path.parent().unwrap())?;
        fs::write(&file_path, "cast test")?;

        cast_to_repo(&file_rel_path, &base, &repo)?;

        let repo_file = repo.join(&file_rel_path);

        // Original location should now be a symlink pointing to the repo target
        let metadata = fs::symlink_metadata(&file_path)?;
        assert!(metadata.file_type().is_symlink());
        assert_eq!(fs::read_link(&file_path)?, repo_file);

        // Repo file should hold the content
        assert_eq!(fs::read_to_string(repo_file)?, "cast test");

        Ok(())
    }
}

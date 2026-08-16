use std::fs::copy as fs_copy;
use std::fs::create_dir_all;
use std::fs::read_dir;
use std::fs::rename as fs_rename;
use std::os::unix::fs::symlink as fs_symlink;
use std::path::absolute;
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow, bail};

fn get_parallel_path(path: &Path, base: &Path, repo: &Path) -> anyhow::Result<PathBuf> {
    let Ok(rel_path) = path.strip_prefix(&base) else {
        bail!(
            "Failed to resolve the path of {} relative to {}.",
            path.display(),
            base.display()
        )
    };

    Ok(repo.join(&rel_path))
}

fn safe_copy(src: &Path, dst: &Path) -> anyhow::Result<()> {
    match dst.try_exists() {
        Ok(true) => Err(anyhow!(
            "Failed to copy to {} because path exists.",
            dst.display()
        )),
        Ok(false) | Err(_) => copy(src, dst)
            .with_context(|| format!("Failed to copy {} to {}.", src.display(), dst.display())),
    }
}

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
            } else {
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

fn safe_rename(src: &Path, dst: &Path) -> anyhow::Result<()> {
    match dst.try_exists() {
        Ok(true) => Err(anyhow!(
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

fn rename(src: &Path, dst: &Path) -> anyhow::Result<()> {
    if let Some(parent) = dst.parent() {
        create_dir_all(parent)?;
    }

    fs_rename(src, dst)?;
    Ok(())
}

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

pub fn cast_to_repo(path: &Path, base: &Path, repo: &Path) -> anyhow::Result<()> {
    let path = absolute(path)?;
    let from = absolute(base)?;
    let to = absolute(repo)?;

    let repo_path = get_parallel_path(&path, &from, &to)?;
    copy(&path, &repo_path)?;
    Ok(())
}

pub fn symlink_to_repo(path: &Path, base: &Path, repo: &Path) -> anyhow::Result<()> {
    let path = absolute(path)?;
    let from = absolute(base)?;
    let to = absolute(repo)?;

    let repo_path = get_parallel_path(&path, &from, &to)?;
    rename(&path, &repo_path)?;
    symlink(&repo_path, &path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_get_parallel_path() {
        let base = Path::new("/home/user/base");
        let repo = Path::new("/home/user/repo");
        let path = Path::new("/home/user/base/sub/file.txt");

        let result = get_parallel_path(path, base, repo).unwrap();
        assert_eq!(result, PathBuf::from("/home/user/repo/sub/file.txt"));

        let invalid_path = Path::new("/other/dir/file.txt");
        assert!(get_parallel_path(invalid_path, base, repo).is_err());
    }

    #[test]
    fn test_safe_copy_file_and_dir() -> anyhow::Result<()> {
        let dir = tempdir()?;
        let src_file = dir.path().join("src.txt");
        let dst_file = dir.path().join("dst.txt");
        fs::write(&src_file, "hello")?;

        // 1. Copy single file
        safe_copy(&src_file, &dst_file)?;
        assert_eq!(fs::read_to_string(&dst_file)?, "hello");

        // 2. Fail when destination already exists
        assert!(safe_copy(&src_file, &dst_file).is_err());

        // 3. Recursive directory copy
        let src_dir = dir.path().join("src_dir");
        let sub_dir = src_dir.join("sub");
        fs::create_dir_all(&sub_dir)?;
        fs::write(src_dir.join("file1.txt"), "content1")?;
        fs::write(sub_dir.join("file2.txt"), "content2")?;

        let dst_dir = dir.path().join("dst_dir");
        safe_copy(&src_dir, &dst_dir)?;

        assert_eq!(fs::read_to_string(dst_dir.join("file1.txt"))?, "content1");
        assert_eq!(
            fs::read_to_string(dst_dir.join("sub/file2.txt"))?,
            "content2"
        );

        Ok(())
    }

    #[test]
    fn test_safe_rename_file_and_dir() -> anyhow::Result<()> {
        let dir = tempdir()?;
        let src_file = dir.path().join("src.txt");
        let dst_file = dir.path().join("dst.txt");
        fs::write(&src_file, "move me")?;

        // 1. Rename single file
        safe_rename(&src_file, &dst_file)?;
        assert!(!src_file.exists());
        assert_eq!(fs::read_to_string(&dst_file)?, "move me");

        // 2. Fail when destination exists
        let new_src = dir.path().join("new_src.txt");
        fs::write(&new_src, "blocked")?;
        assert!(safe_rename(&new_src, &dst_file).is_err());

        // 3. Rename directory
        let src_dir = dir.path().join("src_dir");
        let dst_dir = dir.path().join("dst_dir");
        fs::create_dir_all(&src_dir)?;
        fs::write(src_dir.join("inner.txt"), "inside")?;

        safe_rename(&src_dir, &dst_dir)?;
        assert!(!src_dir.exists());
        assert_eq!(fs::read_to_string(dst_dir.join("inner.txt"))?, "inside");

        Ok(())
    }

    #[test]
    fn test_cast_to_repo() -> anyhow::Result<()> {
        let dir = tempdir()?;
        let base = dir.path().join("base");
        let repo = dir.path().join("repo");
        fs::create_dir_all(&base)?;
        fs::create_dir_all(&repo)?;

        let file_path = base.join("sub/file.txt");
        fs::create_dir_all(file_path.parent().unwrap())?;
        fs::write(&file_path, "cast test")?;

        cast_to_repo(&file_path, &base, &repo)?;

        // Original file should still exist
        assert!(file_path.exists());
        // Parallel path in repo should have the copied content
        let repo_file = repo.join("sub/file.txt");
        assert_eq!(fs::read_to_string(repo_file)?, "cast test");

        Ok(())
    }

    #[test]
    fn test_symlink_to_repo() -> anyhow::Result<()> {
        let dir = tempdir()?;
        let base = dir.path().join("base");
        let repo = dir.path().join("repo");
        fs::create_dir_all(&base)?;
        fs::create_dir_all(&repo)?;

        let file_path = base.join("sub/link_target.txt");
        fs::create_dir_all(file_path.parent().unwrap())?;
        fs::write(&file_path, "symlink test")?;

        symlink_to_repo(&file_path, &base, &repo)?;

        let repo_file = repo.join("sub/link_target.txt");

        // Original location should now be a symlink pointing to the repo target
        let metadata = fs::symlink_metadata(&file_path)?;
        assert!(metadata.file_type().is_symlink());
        assert_eq!(fs::read_link(&file_path)?, repo_file);

        // Repo file should hold the content
        assert_eq!(fs::read_to_string(repo_file)?, "symlink test");

        Ok(())
    }
}

//! Git-derived timestamps for the tar entries.

use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// The mtime used for every tar entry.
///
/// A clean worktree means the archive represents HEAD, so the commit time is
/// used (reproducible builds). Any modification, staged or untracked, falls back
/// to the current time; so does a missing repository or a git failure.
pub fn mtime(root: &Path) -> u64 {
    commit_time(root).unwrap_or_else(now)
}

fn commit_time(root: &Path) -> Option<u64> {
    let status = git(root, &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        return None;
    }
    let log = git(root, &["log", "-1", "--format=%ct"])?;
    log.trim().parse().ok()
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ldtstore-git-{name}-{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn run(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }

    fn commit(dir: &Path, date: &str) {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.com",
                "commit",
                "-qm",
                "test",
            ])
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date)
            .status()
            .expect("run git commit");
        assert!(status.success(), "git commit failed");
    }

    #[test]
    fn clean_repository_uses_the_commit_time() {
        let dir = temp_dir("clean");
        run(&dir, &["init", "-q"]);
        fs::write(dir.join("file"), "one").expect("write file");
        run(&dir, &["add", "."]);
        commit(&dir, "2020-01-02T03:04:05+00:00");

        assert_eq!(mtime(&dir), 1_577_934_245);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dirty_repository_uses_the_current_time() {
        let dir = temp_dir("dirty");
        run(&dir, &["init", "-q"]);
        fs::write(dir.join("file"), "one").expect("write file");
        run(&dir, &["add", "."]);
        commit(&dir, "2020-01-02T03:04:05+00:00");
        fs::write(dir.join("file"), "two").expect("modify file");

        assert!(mtime(&dir).abs_diff(now()) <= 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ignored_files_do_not_count_as_dirty() {
        let dir = temp_dir("ignored");
        run(&dir, &["init", "-q"]);
        fs::write(dir.join(".gitignore"), "build/\n").expect("write ignore file");
        run(&dir, &["add", "."]);
        commit(&dir, "2020-01-02T03:04:05+00:00");
        fs::create_dir_all(dir.join("build")).expect("create ignored dir");
        fs::write(dir.join("build/out"), "artifact").expect("write artifact");

        assert_eq!(mtime(&dir), 1_577_934_245);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_repository_uses_the_current_time() {
        let dir = temp_dir("norepo");
        assert!(mtime(&dir).abs_diff(now()) <= 2);
        let _ = fs::remove_dir_all(&dir);
    }
}

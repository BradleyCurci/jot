use std::process::Command;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitInfo {
    pub repo_root: String,
    pub remote_url: String,
    pub branch: String,
    pub files_changed: Vec<String>,
    pub commit_sha: String,
    pub created_at: String,
}

impl GitInfo {
    pub fn discover() -> Self {
        Self {
            repo_root: git_value(&["rev-parse", "--show-toplevel"]),
            remote_url: git_value(&["remote", "get-url", "origin"]),
            branch: git_value(&["symbolic-ref", "--quiet", "--short", "HEAD"]),
            commit_sha: git_value(&["rev-parse", "--verify", "HEAD"]),
            ..Self::default()
        }
    }
}

fn git_value(args: &[&str]) -> String {
    let Ok(output) = Command::new("git").args(args).output() else {
        return String::new();
    };

    if !output.status.success() {
        return String::new();
    }

    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

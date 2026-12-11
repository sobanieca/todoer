//! The long goals: the files `.todoer/goals/<name>.md`, local only. The front matter holds the
//! `command` of one run and the `status` of the goal. The `## Items` part holds the checkboxes
//! that count the progress. `<name>.log` keeps the output of the runs, and `<name>.lock` is the
//! lock of `goal exec`.

use crate::frontmatter::Document;
use crate::project::{DATA_DIR, read_file, write_file};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

pub const STATUSES: [&str; 3] = ["in-progress", "done", "blocked"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    InProgress,
    Done,
    Blocked,
}

impl Status {
    pub fn parse(text: &str) -> Option<Status> {
        match text {
            "in-progress" => Some(Status::InProgress),
            "done" => Some(Status::Done),
            "blocked" => Some(Status::Blocked),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Status::InProgress => "in-progress",
            Status::Done => "done",
            Status::Blocked => "blocked",
        }
    }
}

pub struct Goal {
    pub name: String,
    pub doc: Document,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Count {
    pub ticked: usize,
    pub total: usize,
}

impl Count {
    pub fn percent(self) -> usize {
        (self.ticked * 100).checked_div(self.total).unwrap_or(0)
    }

    pub fn text(self) -> String {
        format!("{}/{} ({}%)", self.ticked, self.total, self.percent())
    }
}

impl Goal {
    pub fn parse(name: &str, text: &str) -> Goal {
        Goal {
            name: name.to_string(),
            doc: Document::parse(text),
        }
    }

    pub fn command(&self) -> Option<String> {
        self.doc.text("command")
    }

    pub fn status_text(&self) -> Option<String> {
        self.doc.text("status")
    }

    /// The status, or the problem with it, for the message of an error.
    pub fn status(&self) -> Result<Status, String> {
        if !self.doc.has_front() {
            return Err("the file has no front matter".to_string());
        }
        match self.status_text() {
            None => Err("the front matter has no status".to_string()),
            Some(text) => Status::parse(&text).ok_or_else(|| {
                format!(
                    "the status \"{text}\" is not one of {}",
                    STATUSES.join(", ")
                )
            }),
        }
    }

    pub fn state(&self) -> String {
        match self.status() {
            Ok(status) => status.name().to_string(),
            Err(_) => "bad status".to_string(),
        }
    }

    pub fn title(&self) -> String {
        self.doc
            .body
            .lines()
            .skip_while(|line| line.trim() != "# Goal")
            .skip(1)
            .map(str::trim)
            .find(|line| !line.is_empty())
            .filter(|line| !line.starts_with('#'))
            .unwrap_or_default()
            .to_string()
    }

    fn items(&self) -> impl Iterator<Item = (bool, &str)> {
        self.doc
            .body
            .lines()
            .skip_while(|line| !is_heading(line, "Items"))
            .skip(1)
            .take_while(|line| !line.starts_with("# ") && !line.starts_with("## "))
            .filter_map(checkbox)
    }

    pub fn count(&self) -> Count {
        let mut count = Count::default();
        for (ticked, _) in self.items() {
            count.total += 1;
            if ticked {
                count.ticked += 1;
            }
        }
        count
    }

    pub fn next_item(&self) -> Option<String> {
        self.items()
            .find(|(ticked, _)| !ticked)
            .map(|(_, text)| text.to_string())
    }
}

fn is_heading(line: &str, name: &str) -> bool {
    line.strip_prefix("## ")
        .is_some_and(|rest| rest.trim().eq_ignore_ascii_case(name))
}

fn checkbox(line: &str) -> Option<(bool, &str)> {
    let rest = line
        .trim_start()
        .strip_prefix("- ")
        .or_else(|| line.trim_start().strip_prefix("* "))?;
    let (ticked, text) = match rest.strip_prefix("[ ]") {
        Some(text) => (false, text),
        None => (
            true,
            rest.strip_prefix("[x]")
                .or_else(|| rest.strip_prefix("[X]"))?,
        ),
    };
    Some((ticked, text.trim()))
}

pub fn goals_dir(root: &Path) -> PathBuf {
    root.join(DATA_DIR).join("goals")
}

pub fn goal_file(root: &Path, name: &str) -> PathBuf {
    goals_dir(root).join(format!("{name}.md"))
}

pub fn log_file(root: &Path, name: &str) -> PathBuf {
    goals_dir(root).join(format!("{name}.log"))
}

pub fn lock_file(root: &Path, name: &str) -> PathBuf {
    goals_dir(root).join(format!("{name}.lock"))
}

pub fn goal_path(name: &str) -> String {
    format!("{DATA_DIR}/goals/{name}.md")
}

pub fn log_path(name: &str) -> String {
    format!("{DATA_DIR}/goals/{name}.log")
}

pub fn read(root: &Path, name: &str) -> Result<Goal, String> {
    let file = goal_file(root, name);
    if !file.is_file() {
        return Err(format!("there is no goal {name} - run todoer ls"));
    }
    Ok(Goal::parse(name, &read_file(&file)?))
}

pub fn load(root: &Path) -> Result<Vec<Goal>, String> {
    let Ok(entries) = std::fs::read_dir(goals_dir(root)) else {
        return Ok(Vec::new());
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .strip_suffix(".md")
                .map(str::to_string)
        })
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names.iter().map(|name| read(root, name)).collect()
}

pub fn ignore_all(root: &Path) -> Result<(), String> {
    let file = goals_dir(root).join(".gitignore");
    if file.exists() {
        return Ok(());
    }
    write_file(&file, "*\n")
}

/// The runs in the log: one `=== run` line for each.
pub fn runs(root: &Path, name: &str) -> usize {
    std::fs::read_to_string(log_file(root, name))
        .map(|text| {
            text.lines()
                .filter(|line| line.starts_with("=== run "))
                .count()
        })
        .unwrap_or(0)
}

/// The lock of `goal exec`. The operating system releases it when the process ends, also after
/// Ctrl+C, so a lock is never stale.
pub struct RunLock {
    path: PathBuf,
    _file: File,
}

impl RunLock {
    pub fn take(root: &Path, name: &str) -> Result<RunLock, String> {
        let path = lock_file(root, name);
        let file = open_lock(&path)?;
        match file.try_lock() {
            Ok(()) => Ok(RunLock { path, _file: file }),
            Err(TryLockError::WouldBlock) => Err(format!(
                "the goal {name} is running in another todoer goal exec - stop it first"
            )),
            Err(TryLockError::Error(error)) => {
                Err(format!("cannot lock {}: {error}", path.display()))
            }
        }
    }
}

impl Drop for RunLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn open_lock(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|error| format!("cannot open {}: {error}", path.display()))
}

pub fn is_running(root: &Path, name: &str) -> bool {
    let path = lock_file(root, name);
    if !path.exists() {
        return false;
    }
    let Ok(file) = File::open(&path) else {
        return false;
    };
    matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock))
}

pub fn remove(root: &Path, name: &str) -> Result<(), String> {
    for file in [
        goal_file(root, name),
        log_file(root, name),
        lock_file(root, name),
    ] {
        if file.exists() {
            std::fs::remove_file(&file)
                .map_err(|error| format!("cannot remove {}: {error}", file.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOAL: &str = "---\ncommand: run-agent\nstatus: in-progress\n---\n# Goal\nPort the parser.\n\n## Done when\n- [ ] not an item\n\n## Items\n- [x] Read the old parser\n  - [X] a sub step\n- [ ] Write the new parser\n* [ ] Remove the old parser\n- not a checkbox\n\n## Progress\n- [x] not an item\n";

    #[test]
    fn counts_the_items() {
        let goal = Goal::parse("port", GOAL);
        assert_eq!(
            goal.count(),
            Count {
                ticked: 2,
                total: 4
            }
        );
        assert_eq!(goal.count().text(), "2/4 (50%)");
        assert_eq!(goal.next_item().as_deref(), Some("Write the new parser"));
        assert_eq!(goal.title(), "Port the parser.");
        assert_eq!(goal.command().as_deref(), Some("run-agent"));
        assert_eq!(Count::default().text(), "0/0 (0%)");
    }

    #[test]
    fn locks_a_goal_for_one_exec() {
        let root = std::env::temp_dir().join(format!("todoer-goal-lock-{}", std::process::id()));
        std::fs::create_dir_all(goals_dir(&root)).unwrap();
        assert!(!is_running(&root, "port"));
        let lock = RunLock::take(&root, "port").unwrap();
        assert!(is_running(&root, "port"));
        let error = RunLock::take(&root, "port").err().unwrap();
        assert!(error.contains("is running"));
        drop(lock);
        assert!(!is_running(&root, "port"));
        assert!(RunLock::take(&root, "port").is_ok());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reads_the_status_from_the_front_matter_only() {
        assert_eq!(Goal::parse("a", GOAL).status(), Ok(Status::InProgress));
        let done_in_text = Goal::parse("a", "---\ncommand: x\n---\n# Goal\nSTATUS: DONE\n");
        assert_eq!(
            done_in_text.status(),
            Err("the front matter has no status".to_string())
        );
        let unknown = Goal::parse("a", "---\nstatus: finished\n---\n");
        assert!(unknown.status().unwrap_err().contains("\"finished\""));
        let no_front = Goal::parse("a", "status: done\n");
        assert_eq!(
            no_front.status(),
            Err("the file has no front matter".to_string())
        );
        assert_eq!(
            Goal::parse("a", "---\nstatus: blocked\n---\n").status(),
            Ok(Status::Blocked)
        );
    }
}

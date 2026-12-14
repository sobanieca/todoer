//! The duties: temporary jobs in `.todoer/duties/<name>/`, local only. `duty.md` holds the last
//! day of a duty in `until`, and the day of its end in `done`. Each command moves the folders of
//! the duties after their last day to the trash.

use crate::dates::{self, Date};
use crate::frontmatter::Document;
use crate::logger;
use crate::project::{DATA_DIR, Project, read_file, write_file};
use crate::trash;
use std::path::{Path, PathBuf};

pub const DUTY_FILE: &str = "duty.md";

pub struct Duty {
    pub name: String,
    pub doc: Option<Document>,
}

impl Duty {
    pub fn until(&self) -> Option<Date> {
        self.doc
            .as_ref()
            .and_then(|doc| doc.text("until"))
            .and_then(|text| Date::parse(&text))
    }

    pub fn removed(&self) -> Option<Date> {
        self.doc
            .as_ref()
            .and_then(|doc| doc.text("removed"))
            .and_then(|text| Date::parse(&text))
    }

    pub fn from(&self) -> Option<String> {
        self.doc.as_ref().and_then(|doc| doc.text("from"))
    }

    pub fn done(&self) -> Option<String> {
        self.doc.as_ref().and_then(|doc| doc.text("done"))
    }

    pub fn is_done(&self) -> bool {
        self.done().is_some()
    }

    pub fn title(&self) -> String {
        self.doc
            .as_ref()
            .and_then(|doc| {
                doc.body
                    .lines()
                    .find(|line| line.starts_with('#'))
                    .map(|line| line.trim_start_matches('#').trim().to_string())
            })
            .unwrap_or_default()
    }

    pub fn body(&self) -> &str {
        self.doc.as_ref().map(|doc| doc.body.trim()).unwrap_or("")
    }
}

pub fn duties_dir(root: &Path) -> PathBuf {
    root.join(DATA_DIR).join("duties")
}

pub fn duty_dir(root: &Path, name: &str) -> PathBuf {
    duties_dir(root).join(name)
}

pub fn duty_file(root: &Path, name: &str) -> PathBuf {
    duty_dir(root, name).join(DUTY_FILE)
}

pub fn duty_path(name: &str) -> String {
    format!("{DATA_DIR}/duties/{name}/")
}

fn folder_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

pub fn load(root: &Path) -> Result<Vec<Duty>, String> {
    load_dir(&duties_dir(root))
}

/// Reads the duty folders of `dir`: the duties of a scope, or the folders of the trash.
pub fn load_dir(dir: &Path) -> Result<Vec<Duty>, String> {
    let mut duties = Vec::new();
    for name in folder_names(dir) {
        let file = dir.join(&name).join(DUTY_FILE);
        let doc = if file.is_file() {
            Some(Document::parse(&read_file(&file)?))
        } else {
            None
        };
        duties.push(Duty { name, doc });
    }
    Ok(duties)
}

pub fn active(duties: Vec<Duty>) -> Vec<Duty> {
    duties.into_iter().filter(|duty| !duty.is_done()).collect()
}

pub fn ignore_all(root: &Path) -> Result<(), String> {
    ignore_dir(&duties_dir(root))
}

pub fn ignore_dir(dir: &Path) -> Result<(), String> {
    let file = dir.join(".gitignore");
    if file.exists() {
        return Ok(());
    }
    write_file(&file, "*\n")
}

pub fn files(dir: &Path) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    collect_files(dir, "", &mut out);
    out.sort();
    out
}

fn collect_files(dir: &Path, prefix: &str, out: &mut Vec<(String, u64)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let Ok(meta) = std::fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if meta.is_dir() {
            collect_files(&entry.path(), &format!("{name}/"), out);
        } else {
            out.push((name, meta.len()));
        }
    }
}

pub fn count(items: usize, one: &str) -> String {
    if items == 1 {
        format!("1 {one}")
    } else {
        format!("{items} {one}s")
    }
}

/// Moves the folder of a duty to the trash. Returns the text of the move, for a message.
pub fn to_trash(root: &Path, name: &str, today: Date) -> Result<String, String> {
    let folder = duty_dir(root, name);
    let moved = files(&folder).len();
    let in_trash = trash::put(&folder, name, today)?;
    Ok(format!(
        "{name} ({}) to {} - todoer removes it from the trash after {}",
        count(moved, "file"),
        trash::display(&in_trash),
        trash::last_day(today)
    ))
}

pub fn days_left(until: Date, today: Date) -> String {
    match until.days_from(today) {
        0 => "last day".to_string(),
        1 => "1 day left".to_string(),
        days => format!("{days} days left"),
    }
}

/// Moves the duties after their last day to the trash. Reads today only when the scope has duties.
pub fn move_expired(project: &Project) -> Result<(), String> {
    if folder_names(&duties_dir(&project.root)).is_empty() {
        return Ok(());
    }
    let _lock = project.lock()?;
    let duties = load(&project.root)?;
    if duties.is_empty() {
        return Ok(());
    }
    let today = dates::today()?;
    for duty in duties {
        match duty.until() {
            None => logger::warn(&format!(
                "duty {} has no valid until date - fix {}{DUTY_FILE}",
                duty.name,
                project.display(&duty_path(&duty.name))
            )),
            Some(until) if until < today => {
                let moved = to_trash(&project.root, &duty.name, today)?;
                logger::warn(&format!("moved the expired duty {moved}"));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_fields_of_a_duty() {
        let duty = Duty {
            name: "prod-errors".to_string(),
            doc: Some(Document::parse(
                "---\nuntil: 2026-12-18\ndone: 2026-12-12\n---\nIntro.\n## Monitor production\n",
            )),
        };
        assert_eq!(duty.until().unwrap().to_string(), "2026-12-18");
        assert!(duty.is_done());
        assert_eq!(duty.title(), "Monitor production");
        let empty = Duty {
            name: "x".to_string(),
            doc: Some(Document::parse("---\nuntil: 2026-13-01\n---\n")),
        };
        assert_eq!(empty.until(), None);
        assert!(!empty.is_done());
        assert_eq!(empty.title(), "");
    }

    #[test]
    fn counts_the_days_left() {
        let today = Date::parse("2026-12-11").unwrap();
        assert_eq!(days_left(today, today), "last day");
        assert_eq!(days_left(today.add_days(1), today), "1 day left");
        assert_eq!(days_left(today.add_days(7), today), "7 days left");
        assert_eq!(count(1, "file"), "1 file");
        assert_eq!(count(3, "file"), "3 files");
    }
}

//! The trash: `~/.todoer/trash/`, one folder for all scopes. An expired duty and a duty of
//! `duty rm` move there, with `removed` and `from` in their `duty.md`. Each command removes the
//! folders of the trash after `KEEP_DAYS` days.

use crate::dates::{self, Date};
use crate::duties::{self, DUTY_FILE, Duty, files};
use crate::frontmatter::Document;
use crate::logger;
use crate::project::{DATA_DIR, read_file, write_file};
use crate::todos::check_name;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub const KEEP_DAYS: i64 = 30;

fn trash_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(|home| PathBuf::from(home).join(DATA_DIR).join("trash"))
}

pub fn display(name: &str) -> String {
    format!("~/{DATA_DIR}/trash/{name}/")
}

/// Moves the folder of a duty to the trash. Returns the name of the folder in the trash.
pub fn put(folder: &Path, name: &str, today: Date) -> Result<String, String> {
    let trash = trash_dir().ok_or_else(|| {
        format!("HOME is not set - set HOME, so that todoer can move the duty {name} to the trash")
    })?;
    std::fs::create_dir_all(&trash)
        .map_err(|error| format!("cannot make {}: {error}", trash.display()))?;
    let file = folder.join(DUTY_FILE);
    let mut doc = if file.is_file() {
        Document::parse(&read_file(&file)?)
    } else {
        Document::new()
    };
    doc.set("removed", &today.to_string());
    doc.set("from", &folder.display().to_string());
    write_file(&file, &doc.render())?;
    let mut number = 1;
    loop {
        let target_name = match number {
            1 => name.to_string(),
            _ => format!("{name}-{number}"),
        };
        if move_folder(folder, &trash.join(&target_name))? {
            return Ok(target_name);
        }
        number += 1;
    }
}

/// The result of `restore`: the folder of the duty, the number of its files, and the old and the
/// new last day when todoer set a new one.
pub struct Restored {
    pub folder: PathBuf,
    pub files: usize,
    pub new_until: Option<(Option<Date>, Date)>,
}

/// Moves a folder of the trash back to the folder in its `from`. Sets the last day to today +
/// `KEEP_DAYS` when the duty has no valid last day or the last day is before today.
pub fn restore(item: &Duty, today: Date) -> Result<Restored, String> {
    let trash = trash_dir().ok_or_else(|| "HOME is not set - set HOME".to_string())?;
    let source = trash.join(&item.name);
    let target = restore_target(item)?;
    if target.exists() {
        return Err(format!(
            "{} exists - remove it or give the duty another name, then run todoer trash restore {}",
            target.display(),
            item.name
        ));
    }
    let mut doc = item.doc.clone().unwrap_or_else(Document::new);
    let until = item.until();
    let new_until = match until {
        Some(day) if day >= today => None,
        _ => {
            let day = last_day(today);
            doc.set("until", &day.to_string());
            write_file(&source.join(DUTY_FILE), &doc.render())?;
            Some((until, day))
        }
    };
    let files = duties::files(&source).len();
    let duties_dir = target.parent().unwrap_or(&target);
    std::fs::create_dir_all(duties_dir)
        .map_err(|error| format!("cannot make {}: {error}", duties_dir.display()))?;
    duties::ignore_dir(duties_dir)?;
    if !move_folder(&source, &target)? {
        return Err(format!(
            "{} exists - run todoer trash restore again",
            target.display()
        ));
    }
    doc.remove("removed");
    doc.remove("from");
    write_file(&target.join(DUTY_FILE), &doc.render())?;
    Ok(Restored {
        folder: target,
        files,
        new_until,
    })
}

pub fn restore_target(item: &Duty) -> Result<PathBuf, String> {
    let bad = || {
        format!(
            "{} has no valid from - move the folder to .todoer/duties/ yourself",
            display(&item.name)
        )
    };
    let from = PathBuf::from(item.from().ok_or_else(bad)?);
    let name = from
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let parent = from.parent().unwrap_or(&from);
    let in_duties = parent.ends_with(Path::new(DATA_DIR).join("duties"));
    if !from.is_absolute() || !in_duties || check_name("duty", &name).is_err() {
        return Err(bad());
    }
    Ok(from)
}

/// Moves a folder. When `to` is on another file system, copies the folder first. Returns false
/// when `to` exists.
fn move_folder(from: &Path, to: &Path) -> Result<bool, String> {
    if to.exists() {
        return Ok(false);
    }
    let failed = |error: std::io::Error| {
        format!(
            "cannot move {} to {}: {error}",
            from.display(),
            to.display()
        )
    };
    match std::fs::rename(from, to) {
        Ok(()) => Ok(true),
        Err(_) if to.exists() => Ok(false),
        Err(error) if error.kind() == ErrorKind::CrossesDevices => {
            let name = to
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let copy = to.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
            let _ = std::fs::remove_dir_all(&copy);
            let result = copy_dir(from, &copy).and_then(|()| match std::fs::rename(&copy, to) {
                Ok(()) => Ok(true),
                Err(_) if to.exists() => Ok(false),
                Err(error) => Err(failed(error)),
            });
            if result != Ok(true) {
                let _ = std::fs::remove_dir_all(&copy);
                return result;
            }
            remove_all(from)?;
            Ok(true)
        }
        Err(error) => Err(failed(error)),
    }
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir(to).map_err(|error| format!("cannot make {}: {error}", to.display()))?;
    let entries = std::fs::read_dir(from)
        .map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", from.display()))?;
        let path = entry.path();
        let target = to.join(entry.file_name());
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let result = if meta.is_dir() {
            copy_dir(&path, &target)
        } else if meta.is_symlink() {
            copy_link(&path, &target)
        } else {
            std::fs::copy(&path, &target)
                .map(|_| ())
                .map_err(|error| format!("cannot copy {}: {error}", path.display()))
        };
        result?;
    }
    Ok(())
}

#[cfg(unix)]
fn copy_link(path: &Path, target: &Path) -> Result<(), String> {
    std::fs::read_link(path)
        .and_then(|link| std::os::unix::fs::symlink(link, target))
        .map_err(|error| format!("cannot copy {}: {error}", path.display()))
}

#[cfg(not(unix))]
fn copy_link(path: &Path, _target: &Path) -> Result<(), String> {
    Err(format!("cannot copy the link {}", path.display()))
}

fn remove_all(folder: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(format!("cannot remove {}: {error}", folder.display()))
        }
        _ => Ok(()),
    }
}

/// The folders of the trash, by name.
pub fn load() -> Result<Vec<Duty>, String> {
    match trash_dir() {
        Some(trash) => duties::load_dir(&trash),
        None => Ok(Vec::new()),
    }
}

/// Removes a folder of the trash. Returns the number of its files.
pub fn remove(name: &str) -> Result<usize, String> {
    let Some(trash) = trash_dir() else {
        return Ok(0);
    };
    let folder = trash.join(name);
    let removed = files(&folder).len();
    remove_all(&folder)?;
    Ok(removed)
}

/// The last day of a folder in the trash.
pub fn last_day(removed: Date) -> Date {
    removed.add_days(KEEP_DAYS)
}

/// Removes the folders of the trash after their last day. Reads today only when the trash has
/// folders.
pub fn remove_old() -> Result<(), String> {
    let items = load()?;
    if items.is_empty() {
        return Ok(());
    }
    let today = dates::today()?;
    for item in items {
        match item.removed() {
            None => logger::warn(&format!(
                "{} has no valid removed date - fix its {DUTY_FILE}, or run todoer trash clear",
                display(&item.name)
            )),
            Some(removed) if last_day(removed) < today => {
                remove(&item.name)?;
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
    fn copies_a_folder_with_its_subfolders() {
        let root = std::env::temp_dir().join(format!("todoer-trash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("from/data")).unwrap();
        std::fs::write(root.join("from/duty.md"), "Duty.\n").unwrap();
        std::fs::write(root.join("from/data/known.json"), "[]\n").unwrap();
        copy_dir(&root.join("from"), &root.join("to")).unwrap();
        assert_eq!(
            std::fs::read_to_string(root.join("to/data/known.json")).unwrap(),
            "[]\n"
        );
        assert!(copy_dir(&root.join("from"), &root.join("to")).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn keeps_a_folder_for_30_days() {
        let removed = Date::parse("2026-12-14").unwrap();
        assert_eq!(last_day(removed).to_string(), "2027-01-13");
    }
}

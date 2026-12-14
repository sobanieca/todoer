//! `todoer trash` lists the folders of the trash, `~/.todoer/trash/`. `todoer trash restore`
//! moves them back, and `todoer trash clear` removes them.

use crate::args::{self, Args, Flag, switch};
use crate::colors;
use crate::dates::{self, Date};
use crate::duties::{Duty, count, days_left};
use crate::logger;
use crate::project::{Project, home_dir};
use crate::trash;

const LIST_USAGE: &str = "todoer trash";
const RESTORE_USAGE: &str = "todoer trash restore <name>...";
const CLEAR_USAGE: &str = "todoer trash clear [-c | --confirm]";
const CLEAR_FLAGS: &[Flag] = &[switch("confirm", Some('c'))];

fn usage_all() -> String {
    format!("use:\n  {LIST_USAGE}\n  {RESTORE_USAGE}\n  {CLEAR_USAGE}")
}

pub fn run(raw: &[String]) -> Result<(), String> {
    let first = raw.first().map(String::as_str).unwrap_or("");
    let (rest, flags, name) = match first {
        "clear" => (&raw[1..], CLEAR_FLAGS, "trash clear"),
        "restore" => (&raw[1..], &[] as &[Flag], "trash restore"),
        _ if first.is_empty() || first.starts_with('-') => (raw, &[] as &[Flag], "trash"),
        _ => {
            return Err(format!(
                "unknown command \"todoer trash {first}\"\n{}",
                usage_all()
            ));
        }
    };
    let parsed = args::parse(rest, flags, name)?;
    if parsed.has("help") {
        println!("{}", usage_all());
        return Ok(());
    }
    match first {
        "clear" => {
            parsed.expect_positional(0, 0, CLEAR_USAGE)?;
            clear_all(&parsed)
        }
        "restore" => restore(&parsed),
        _ => list(),
    }
}

fn load() -> Result<Vec<Duty>, String> {
    Project::find()?;
    trash::load()
}

fn list() -> Result<(), String> {
    let items = load()?;
    if items.is_empty() {
        println!("the trash is empty");
        return Ok(());
    }
    print_items(&items, dates::today()?);
    Ok(())
}

fn kept_text(item: &Duty, today: Date) -> String {
    match item.removed() {
        Some(removed) => {
            let last = trash::last_day(removed);
            format!("kept until {last} ({})", days_left(last, today))
        }
        None => colors::gray("no valid removed date"),
    }
}

fn from_text(item: &Duty) -> String {
    shorten(&item.from().unwrap_or_default())
}

fn shorten(path: &str) -> String {
    let from = path.to_string();
    match home_dir() {
        Ok(home) => match from.strip_prefix(&home.display().to_string()) {
            Some(rest) if rest.starts_with('/') => format!("~{rest}"),
            _ => from,
        },
        Err(_) => from,
    }
}

fn print_items(items: &[Duty], today: Date) {
    let name_width = items.iter().map(|item| item.name.len()).max().unwrap_or(0);
    let kept: Vec<String> = items.iter().map(|item| kept_text(item, today)).collect();
    let kept_width = kept
        .iter()
        .map(|text| colors::width(text))
        .max()
        .unwrap_or(0);
    println!("trash ~/.todoer/trash/:");
    for (item, kept) in items.iter().zip(&kept) {
        let line = format!(
            "  {}  {}  {}",
            colors::pad(&item.name, name_width),
            colors::pad(kept, kept_width),
            item.title()
        );
        println!("{}", line.trim_end());
        let from = from_text(item);
        if !from.is_empty() {
            println!(
                "  {}  {}",
                " ".repeat(name_width),
                colors::gray(&format!("from {from}"))
            );
        }
    }
}

fn restore(args: &Args) -> Result<(), String> {
    if args.positional.is_empty() {
        return Err(format!("use: {RESTORE_USAGE}"));
    }
    let items = load()?;
    let mut chosen = Vec::new();
    for name in &args.positional {
        let name = name
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or(name);
        let item = items
            .iter()
            .find(|item| item.name == name)
            .ok_or_else(|| format!("there is no folder {name} in the trash - run todoer trash"))?;
        let target = trash::restore_target(item)?;
        if target.exists() {
            return Err(format!(
                "{} exists - remove it or give the duty another name, then run todoer trash restore {name}",
                shorten(&target.display().to_string())
            ));
        }
        chosen.push(item);
    }
    let today = dates::today()?;
    for item in chosen {
        let restored = trash::restore(item, today)?;
        let folder = shorten(&restored.folder.display().to_string());
        let duty = restored
            .folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        println!(
            "restored {} to {folder}/ ({})",
            item.name,
            count(restored.files, "file")
        );
        if let Some((old, new)) = restored.new_until {
            let was = match old {
                Some(day) => format!("ended on {day}"),
                None => "had no valid until date".to_string(),
            };
            logger::warn(&format!(
                "the duty {duty} {was} - todoer set its last day to {new}"
            ));
        }
    }
    Ok(())
}

fn clear_all(args: &Args) -> Result<(), String> {
    let items = load()?;
    if items.is_empty() {
        println!("the trash is empty");
        return Ok(());
    }
    if !args.has("confirm") {
        print_items(&items, dates::today()?);
        println!();
        println!(
            "run todoer trash clear --confirm to remove {} now",
            count(items.len(), "folder")
        );
        return Ok(());
    }
    for item in &items {
        let removed = trash::remove(&item.name)?;
        println!(
            "removed {} ({})",
            trash::display(&item.name),
            count(removed, "file")
        );
    }
    Ok(())
}

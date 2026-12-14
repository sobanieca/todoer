//! `todoer duty ...`: add, show, done and rm, on the duties of the scope. Duties are local only.
//! `rm` moves a duty to the trash.

use crate::args::{self, Args, Flag, option};
use crate::colors;
use crate::dates::{self, Date};
use crate::duties::{
    self, DUTY_FILE, Duty, count, days_left, duty_dir, duty_file, duty_path, ignore_all,
};
use crate::frontmatter::Document;
use crate::json::Value;
use crate::project::{Project, read_file, write_file};
use crate::terminal;
use crate::todos::{check_name, name_of};

struct Sub {
    name: &'static str,
    usage: &'static str,
    flags: &'static [Flag],
    run: fn(&Args) -> Result<(), String>,
}

const ADD_FLAGS: &[Flag] = &[option("days", None), option("until", None)];

const SUBS: &[Sub] = &[
    Sub {
        name: "add",
        usage: "todoer duty add <name> (--days N | --until YYYY-MM-DD) [text]",
        flags: ADD_FLAGS,
        run: add,
    },
    Sub {
        name: "show",
        usage: "todoer duty show <name>",
        flags: &[],
        run: show,
    },
    Sub {
        name: "done",
        usage: "todoer duty done <name>...",
        flags: &[],
        run: done,
    },
    Sub {
        name: "rm",
        usage: "todoer duty rm <name>...",
        flags: &[],
        run: rm,
    },
];

pub fn run(raw: &[String]) -> Result<(), String> {
    let Some(name) = raw.first() else {
        return Err(usage_all());
    };
    if name == "--help" || name == "-h" || name == "help" {
        println!("{}", usage_all());
        return Ok(());
    }
    let sub = SUBS
        .iter()
        .find(|sub| sub.name == name)
        .ok_or_else(|| format!("unknown command \"todoer duty {name}\"\n{}", usage_all()))?;
    let parsed = args::parse(&raw[1..], sub.flags, &format!("duty {name}"))?;
    if parsed.has("help") {
        println!("use: {}", sub.usage);
        return Ok(());
    }
    (sub.run)(&parsed)
}

fn usage_all() -> String {
    let mut out = String::from("use:\n");
    for sub in SUBS {
        out.push_str(&format!("  {}\n", sub.usage));
    }
    out.trim_end().to_string()
}

fn last_day(args: &Args, today: Date) -> Result<Date, String> {
    let until = match (args.number("days")?, args.value("until")) {
        (Some(_), Some(_)) => return Err("use --days or --until, not both".to_string()),
        (None, None) => {
            return Err(format!("a duty needs a last day - use {}", SUBS[0].usage));
        }
        (Some(days), None) => today.add_days(days as i64),
        (None, Some(text)) => dates::parse(text)?,
    };
    if until < today {
        return Err(format!(
            "the last day {until} is before today, {today} - give today or a later day"
        ));
    }
    Ok(until)
}

fn require<'a>(duties: &'a [Duty], name: &str) -> Result<&'a Duty, String> {
    duties
        .iter()
        .find(|duty| duty.name == name)
        .ok_or_else(|| format!("there is no duty {name} - run todoer ls"))
}

fn add(args: &Args) -> Result<(), String> {
    let usage = SUBS[0].usage;
    let Some(name) = args.positional.first() else {
        return Err(format!("a duty needs a name - use {usage}"));
    };
    check_name("duty", name)?;
    let project = Project::find()?;
    let _lock = project.lock()?;
    let until = last_day(args, dates::today()?)?;
    let text = if args.positional.len() > 1 {
        args.positional[1..].join(" ")
    } else {
        terminal::read_stdin_if_piped()?
    };
    let text = text.trim();
    let file = duty_file(&project.root, name);
    let mut doc = if file.is_file() {
        Document::parse(&read_file(&file)?)
    } else if text.is_empty() {
        return Err(format!(
            "a new duty needs a text: what the duty is - use {usage}"
        ));
    } else {
        Document::new()
    };
    doc.set("until", &until.to_string());
    doc.remove("done");
    if !text.is_empty() {
        doc.body = format!("{text}\n");
    }
    ignore_all(&project.root)?;
    write_file(&file, &doc.render())?;
    println!("{}", project.display(&duty_path(name)));
    Ok(())
}

pub fn until_text(duty: &Duty, today: Date) -> String {
    match duty.until() {
        Some(until) => format!("until {until} ({})", days_left(until, today)),
        None => colors::gray("no valid until date"),
    }
}

pub fn duty_json(project: &Project, duty: &Duty, today: Date) -> Value {
    let mut fields = vec![
        ("name", Value::str(&duty.name)),
        (
            "folder",
            Value::str(&project.display(&duty_path(&duty.name))),
        ),
        ("title", Value::str(&duty.title())),
    ];
    if let Some(until) = duty.until() {
        fields.push(("until", Value::str(&until.to_string())));
        fields.push(("days_left", Value::Number(until.days_from(today) as f64)));
    }
    Value::object(fields)
}

fn show(args: &Args) -> Result<(), String> {
    args.expect_positional(1, 1, SUBS[1].usage)?;
    let project = Project::find()?;
    let all = duties::load(&project.root)?;
    let name = name_of(&args.positional[0]);
    let duty = require(&all, &name)?;
    let today = dates::today()?;
    let state = match duty.done() {
        Some(day) => format!("done on {day}; todoer keeps the folder until the last day"),
        None => "active".to_string(),
    };
    let files: Vec<String> = duties::files(&duty_dir(&project.root, &name))
        .into_iter()
        .map(|(file, size)| format!("{file} ({})", count(size as usize, "byte")))
        .collect();
    println!("{}", colors::bold(&name));
    println!("  folder:  {}", project.display(&duty_path(&name)));
    println!(
        "  until:   {}",
        until_text(duty, today).trim_start_matches("until ")
    );
    println!("  state:   {state}");
    if files.is_empty() {
        println!("  files:   {}", colors::gray("none"));
    } else {
        println!(
            "  files:   {}",
            files.join(&format!("\n{}", " ".repeat(11)))
        );
    }
    if duty.doc.is_none() {
        crate::logger::warn(&format!(
            "the duty {name} has no {DUTY_FILE} - write it, or run todoer duty rm {name}"
        ));
    }
    let body = duty.body();
    if !body.is_empty() {
        println!();
        println!("{body}");
    }
    Ok(())
}

fn names(args: &Args, usage: &str) -> Result<Vec<String>, String> {
    if args.positional.is_empty() {
        return Err(format!("use: {usage}"));
    }
    Ok(args.positional.iter().map(|arg| name_of(arg)).collect())
}

fn done(args: &Args) -> Result<(), String> {
    let names = names(args, SUBS[2].usage)?;
    let project = Project::find()?;
    let _lock = project.lock()?;
    let all = duties::load(&project.root)?;
    for name in &names {
        let duty = require(&all, name)?;
        if duty.doc.is_none() || duty.until().is_none() {
            return Err(format!(
                "duty {name} has no valid until date - fix {}{DUTY_FILE}, or run todoer duty rm {name}",
                project.display(&duty_path(name))
            ));
        }
    }
    let today = dates::today()?;
    for name in &names {
        let duty = require(&all, name)?;
        let until = duty.until().unwrap_or(today);
        if !duty.is_done() {
            let mut doc = duty.doc.clone().unwrap_or_else(Document::new);
            doc.set("done", &today.to_string());
            write_file(&duty_file(&project.root, name), &doc.render())?;
        }
        println!("done: {name} - todoer moves the folder to the trash after {until}");
    }
    Ok(())
}

fn rm(args: &Args) -> Result<(), String> {
    let names = names(args, SUBS[3].usage)?;
    let project = Project::find()?;
    let _lock = project.lock()?;
    let all = duties::load(&project.root)?;
    for name in &names {
        require(&all, name)?;
    }
    let today = dates::today()?;
    for name in &names {
        println!(
            "moved the duty {}",
            duties::to_trash(&project.root, name, today)?
        );
    }
    Ok(())
}

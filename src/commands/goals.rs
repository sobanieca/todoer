//! `todoer goal ...`: add, exec, next, show and rm, on the long goals of the scope. Goals are
//! local only. `exec` runs the command of a goal in a loop until the status in the front matter
//! stops it.

use crate::args::{self, Args, Flag, switch};
use crate::colors;
use crate::dates::{self, Clock, span};
use crate::goals::{
    self, Count, Goal, RunLock, STATUSES, Status, goal_file, goal_path, ignore_all, log_file,
    log_path,
};
use crate::json::Value;
use crate::logger;
use crate::project::{Project, read_file, write_file};
use crate::terminal;
use crate::todos::{check_name, name_of};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

struct Sub {
    name: &'static str,
    usage: &'static str,
    flags: &'static [Flag],
    run: fn(&Args) -> Result<(), String>,
}

const SUBS: &[Sub] = &[
    Sub {
        name: "add",
        usage: "todoer goal add <name> [text]",
        flags: &[],
        run: add,
    },
    Sub {
        name: "exec",
        usage: "todoer goal exec <name> [--quiet]",
        flags: &[switch("quiet", Some('q'))],
        run: exec,
    },
    Sub {
        name: "next",
        usage: "todoer goal next <name>",
        flags: &[],
        run: next,
    },
    Sub {
        name: "show",
        usage: "todoer goal show <name>",
        flags: &[],
        run: show,
    },
    Sub {
        name: "rm",
        usage: "todoer goal rm <name>...",
        flags: &[],
        run: rm,
    },
];

const OK_WAIT: Duration = Duration::from_secs(30);
const FAILED_WAIT: Duration = Duration::from_secs(15 * 60);
const STALLED_RUNS: usize = 3;
const LOG_LINES: usize = 20;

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
        .ok_or_else(|| format!("unknown command \"todoer goal {name}\"\n{}", usage_all()))?;
    let parsed = args::parse(&raw[1..], sub.flags, &format!("goal {name}"))?;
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

fn one_name(args: &Args, usage: &str) -> Result<String, String> {
    args.expect_positional(1, 1, usage)?;
    Ok(name_of(&args.positional[0]))
}

fn add(args: &Args) -> Result<(), String> {
    let usage = SUBS[0].usage;
    let Some(name) = args.positional.first() else {
        return Err(format!("a goal needs a name - use {usage}"));
    };
    check_name("goal", name)?;
    let project = Project::find()?;
    let _lock = project.lock()?;
    let file = goal_file(&project.root, name);
    if file.exists() {
        return Err(format!(
            "the goal {name} exists - edit {}, or run todoer goal rm {name}",
            project.display(&goal_path(name))
        ));
    }
    let text = if args.positional.len() > 1 {
        args.positional[1..].join(" ")
    } else {
        terminal::read_stdin_if_piped()?
    };
    let text = text.trim();
    if text.is_empty() {
        return Err(format!(
            "a goal needs a text with a front matter and the parts of the goal - write it on stdin: {usage}"
        ));
    }
    let mut goal = Goal::parse(name, &format!("{text}\n"));
    if goal.command().is_none() {
        return Err(
            "the goal needs a command in the front matter - add the line \"command: <the agent command of one run>\""
                .to_string(),
        );
    }
    match goal.status_text() {
        None => goal.doc.set("status", Status::InProgress.name()),
        Some(text) if Status::parse(&text).is_none() => {
            return Err(format!(
                "the status \"{text}\" is not one of {} - write status: in-progress",
                STATUSES.join(", ")
            ));
        }
        Some(_) => {}
    }
    if goal.count().total == 0 {
        logger::warn(&format!(
            "the goal {name} has no items - add \"- [ ] <item>\" lines under \"## Items\""
        ));
    }
    ignore_all(&project.root)?;
    write_file(&file, &goal.doc.render())?;
    println!("{}", project.display(&goal_path(name)));
    Ok(())
}

fn rules(in_git: bool) -> String {
    let steps: [(bool, &str); 9] = [
        (
            false,
            "Read the goal file below. Read Progress, Blocked and Decisions first.",
        ),
        (
            true,
            "Run git status. Changes that are not committed show that a run stopped in the middle of an item. Find that item, usually the first item that is not ticked. Finish it from where it stopped, check it, and do the steps for a done item. Do not discard the changes.",
        ),
        (
            false,
            "Else, do the first item that is not ticked. Do one item in a run. Check it as the item says: run the tests, the lint or the program.",
        ),
        (
            false,
            "When a choice is not clear, make the safest and simplest choice. Write it in Decisions, with the date and the reason, and continue. Write in Blocked only what needs the person: an account, money, access or a legal question.",
        ),
        (
            true,
            "Commit the item if the git rules of the person and of the project allow it. Do not push.",
        ),
        (
            false,
            "Tick the item: change \"- [ ]\" to \"- [x]\". Add one line to Progress: the date, what you did, the commit, and what the next run must know.",
        ),
        (
            false,
            "Write in Blocked each action that was denied, and each step that you did not do, with the reason.",
        ),
        (
            false,
            "Set status in the front matter. Write \"status: done\" when every item is ticked and every check of \"Done when\" passes. Write \"status: blocked\" when no work can continue without the person. Else keep \"status: in-progress\". The loop reads only this field, not the text.",
        ),
        (
            false,
            "Do not change the command in the front matter. Save the goal file before the run ends.",
        ),
    ];
    let mut out = String::new();
    let mut number = 0;
    for (needs_git, text) in steps {
        if needs_git && !in_git {
            continue;
        }
        number += 1;
        let text = if in_git {
            text.to_string()
        } else {
            text.replace(", the commit,", ",").replace("Else, do", "Do")
        };
        out.push_str(&format!("{number}. {text}\n"));
    }
    out
}

fn next(args: &Args) -> Result<(), String> {
    let name = one_name(args, SUBS[2].usage)?;
    let project = Project::find()?;
    let goal = goals::read(&project.root, &name)?;
    let path = project.display(&goal_path(&name));
    println!("# One run of the goal {name}");
    println!();
    println!(
        "You do one run of a long goal. A loop starts the runs, and nobody watches them. The goal file {path} is the memory of the goal. Edit it in place."
    );
    println!();
    print!("{}", rules(project.in_git));
    println!();
    println!("--- {path}");
    print!("{}", read_file(&goal_file(&project.root, &name))?);
    if goal.status().is_err() {
        logger::warn(&format!(
            "the goal {name} has no valid status - write status: in-progress in the front matter"
        ));
    }
    Ok(())
}

fn log_tail(project: &Project, name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(log_file(&project.root, name)).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(LOG_LINES);
    lines[start..].iter().map(|line| line.to_string()).collect()
}

fn loop_state(project: &Project, goal: &Goal) -> String {
    if goals::is_running(&project.root, &goal.name) {
        "running".to_string()
    } else {
        goal.state()
    }
}

fn show(args: &Args) -> Result<(), String> {
    let name = one_name(args, SUBS[3].usage)?;
    let project = Project::find()?;
    let goal = goals::read(&project.root, &name)?;
    let count = goal.count();
    let running = goals::is_running(&project.root, &name);
    let status = match goal.status() {
        Ok(status) => status.name().to_string(),
        Err(problem) => colors::red(&problem),
    };
    let runs = goals::runs(&project.root, &name);
    let rows = [
        ("file", project.display(&goal_path(&name))),
        ("status", status),
        ("items", count.text()),
        (
            "next",
            goal.next_item().unwrap_or_else(|| colors::gray("none")),
        ),
        (
            "loop",
            if running {
                "running".to_string()
            } else {
                colors::gray("not running")
            },
        ),
        (
            "log",
            format!(
                "{} ({})",
                project.display(&log_path(&name)),
                crate::duties::count(runs, "run")
            ),
        ),
    ];
    println!("{}", colors::bold(&name));
    for (key, value) in rows {
        println!("  {}  {value}", colors::pad(&format!("{key}:"), 7));
    }
    let body = goal.doc.body.trim();
    if !body.is_empty() {
        println!();
        println!("{body}");
    }
    let tail = log_tail(&project, &name);
    if !tail.is_empty() {
        println!();
        println!(
            "{}",
            colors::gray(&format!(
                "--- the end of {}",
                project.display(&log_path(&name))
            ))
        );
        for line in tail {
            println!("{line}");
        }
    }
    Ok(())
}

fn rm(args: &Args) -> Result<(), String> {
    if args.positional.is_empty() {
        return Err(format!("use: {}", SUBS[4].usage));
    }
    let names: Vec<String> = args.positional.iter().map(|arg| name_of(arg)).collect();
    let project = Project::find()?;
    let _lock = project.lock()?;
    for name in &names {
        goals::read(&project.root, name)?;
        if goals::is_running(&project.root, name) {
            return Err(format!(
                "the goal {name} is running - stop its todoer goal exec first"
            ));
        }
    }
    for name in &names {
        goals::remove(&project.root, name)?;
        println!("removed the goal {name} and its log");
    }
    Ok(())
}

pub fn goal_json(project: &Project, goal: &Goal) -> Value {
    let count = goal.count();
    Value::object(vec![
        ("name", Value::str(&goal.name)),
        ("file", Value::str(&project.display(&goal_path(&goal.name)))),
        ("title", Value::str(&goal.title())),
        ("status", Value::str(&goal.state())),
        (
            "running",
            Value::Bool(goals::is_running(&project.root, &goal.name)),
        ),
        ("ticked", Value::Number(count.ticked as f64)),
        ("items", Value::Number(count.total as f64)),
    ])
}

pub fn print_goals(project: &Project, goals: &[Goal]) {
    let rows: Vec<(String, String, String)> = goals
        .iter()
        .map(|goal| {
            let count = goal.count();
            (
                goal.name.clone(),
                format!("{}% ({}/{})", count.percent(), count.ticked, count.total),
                loop_state(project, goal),
            )
        })
        .collect();
    let name_width = rows.iter().map(|row| row.0.len()).max().unwrap_or(0);
    let count_width = rows.iter().map(|row| row.1.len()).max().unwrap_or(0);
    println!("goals:");
    for (name, count, state) in rows {
        println!(
            "  {}  {}  {state}",
            colors::pad(&name, name_width),
            colors::pad(&count, count_width)
        );
    }
}

fn waits() -> Result<(Duration, Duration), String> {
    let Some(text) = std::env::var("TODOER_GOAL_WAITS")
        .ok()
        .filter(|text| !text.is_empty())
    else {
        return Ok((OK_WAIT, FAILED_WAIT));
    };
    let bad = || format!("bad TODOER_GOAL_WAITS '{text}' - use <seconds>,<seconds>");
    let (ok, failed) = text.split_once(',').ok_or_else(bad)?;
    let seconds = |part: &str| part.trim().parse::<u64>().map_err(|_| bad());
    Ok((
        Duration::from_secs(seconds(ok)?),
        Duration::from_secs(seconds(failed)?),
    ))
}

fn blocked_error(project: &Project, name: &str) -> String {
    format!(
        "the goal {name} is blocked - read Blocked in {}, do what it asks, set status: in-progress and run todoer goal exec {name} again",
        project.display(&goal_path(name))
    )
}

fn bad_status_error(project: &Project, name: &str, problem: &str) -> String {
    format!(
        "the goal {name} stops: {problem} - write status: in-progress, done or blocked in the front matter of {}",
        project.display(&goal_path(name))
    )
}

struct Totals {
    runs: usize,
    count: Count,
}

fn finish(clock: &Clock, word: &str, totals: &Totals) {
    println!(
        "[{}] {word} - {}/{} in {}, {}",
        clock.now(),
        totals.count.ticked,
        totals.count.total,
        crate::duties::count(totals.runs, "run"),
        span(clock.elapsed())
    );
}

fn exec(args: &Args) -> Result<(), String> {
    let name = one_name(args, SUBS[1].usage)?;
    let quiet = args.has("quiet");
    let project = Project::find()?;
    let goal = goals::read(&project.root, &name)?;
    let _run_lock = RunLock::take(&project.root, &name)?;
    let (ok_wait, failed_wait) = waits()?;
    let clock = Clock::start()?;
    match goal.status() {
        Err(problem) => return Err(bad_status_error(&project, &name, &problem)),
        Ok(Status::Done) => {
            println!("goal {name}: {} done", goal.count().text());
            return Ok(());
        }
        Ok(Status::Blocked) => return Err(blocked_error(&project, &name)),
        Ok(Status::InProgress) => {}
    }
    println!("goal {name}: {} in-progress", goal.count().text());
    let mut run = goals::runs(&project.root, &name);
    let mut totals = Totals {
        runs: 0,
        count: goal.count(),
    };
    let mut stalled = 0;
    loop {
        let goal = goals::read(&project.root, &name)?;
        let command = goal.command().ok_or_else(|| {
            format!(
                "the goal {name} has no command - add \"command: <the agent command of one run>\" to the front matter of {}",
                project.display(&goal_path(&name))
            )
        })?;
        let before = goal.count();
        run += 1;
        totals.runs += 1;
        let next = goal.next_item().unwrap_or_else(|| "none".to_string());
        println!("[{}] run {run} - next item: {next}", clock.now());
        let started = clock.elapsed();
        let code = run_once(&project, &name, &command, run, quiet, &clock)?;
        let took = span(clock.elapsed().saturating_sub(started));
        let goal = goals::read(&project.root, &name)?;
        totals.count = goal.count();
        let ticked = totals.count.ticked.saturating_sub(before.ticked);
        let status = goal.status();
        let continues = status == Ok(Status::InProgress);
        let exit = code.map_or("killed".to_string(), |code| format!("exit {code}"));
        if code == Some(0) {
            stalled = if ticked == 0 { stalled + 1 } else { 0 };
            println!(
                "[{}] run {run} ended ({exit}, {took}) - ticked {} - {}",
                clock.now(),
                crate::duties::count(ticked, "item"),
                totals.count.text()
            );
        } else if continues {
            println!(
                "[{}] run {run} failed ({exit}, {took}) - retry at {}",
                clock.now(),
                clock.at(failed_wait)
            );
        } else {
            println!("[{}] run {run} failed ({exit}, {took})", clock.now());
        }
        match status {
            Ok(Status::Done) => {
                finish(&clock, "DONE", &totals);
                return Ok(());
            }
            Ok(Status::Blocked) => {
                finish(&clock, "BLOCKED", &totals);
                return Err(blocked_error(&project, &name));
            }
            Err(problem) => {
                finish(&clock, "STOPPED", &totals);
                return Err(bad_status_error(&project, &name, &problem));
            }
            Ok(Status::InProgress) => {}
        }
        if stalled >= STALLED_RUNS {
            finish(&clock, "STALLED", &totals);
            return Err(format!(
                "the goal {name} is stalled: {STALLED_RUNS} runs in a row ticked no item - read {} and the end of {}, fix the goal and run todoer goal exec {name} again",
                project.display(&goal_path(&name)),
                project.display(&log_path(&name))
            ));
        }
        std::thread::sleep(if code == Some(0) {
            ok_wait
        } else {
            failed_wait
        });
    }
}

fn run_once(
    project: &Project,
    name: &str,
    command: &str,
    run: usize,
    quiet: bool,
    clock: &Clock,
) -> Result<Option<i32>, String> {
    let log_name = log_file(&project.root, name);
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_name)
        .map_err(|error| format!("cannot open {}: {error}", log_name.display()))?;
    let write_error =
        |error: std::io::Error| format!("cannot write {}: {error}", log_name.display());
    writeln!(log, "=== run {run} {} {}", dates::today()?, clock.now()).map_err(write_error)?;
    let (reader, writer) =
        std::io::pipe().map_err(|error| format!("cannot make a pipe: {error}"))?;
    let mut child = {
        let errors = writer
            .try_clone()
            .map_err(|error| format!("cannot make a pipe: {error}"))?;
        Command::new("sh")
            .arg("-c")
            .arg(command)
            .current_dir(&project.root)
            .stdin(Stdio::null())
            .stdout(writer)
            .stderr(errors)
            .spawn()
            .map_err(|error| format!("cannot run the command of the goal {name}: {error}"))?
    };
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();
    let stdout = std::io::stdout();
    loop {
        line.clear();
        let read = reader
            .read_until(b'\n', &mut line)
            .map_err(|error| format!("cannot read the output of the command: {error}"))?;
        if read == 0 {
            break;
        }
        log.write_all(&line).map_err(write_error)?;
        if !line.ends_with(b"\n") {
            log.write_all(b"\n").map_err(write_error)?;
        }
        if !quiet {
            let text = String::from_utf8_lossy(&line);
            let mut out = stdout.lock();
            let _ = writeln!(out, "  {}", text.trim_end_matches(['\n', '\r']));
            let _ = out.flush();
        }
    }
    let status = child
        .wait()
        .map_err(|error| format!("cannot wait for the command: {error}"))?;
    Ok(status.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_the_git_steps_outside_git() {
        let with_git = rules(true);
        let without = rules(false);
        assert!(with_git.contains("git status"));
        assert!(with_git.contains("the commit,"));
        assert!(!without.contains("git"));
        assert!(!without.contains("commit"));
        assert!(without.starts_with("1. Read the goal file"));
        assert!(without.contains("\n2. Do the first item"));
        assert!(without.contains("\n7. Do not change the command"));
    }
}

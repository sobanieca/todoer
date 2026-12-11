//! `ls`, `show`, `add` and `done`, on the todos of the root. `ls` also lists the active duties
//! and the goals.
//! No command commits.

use crate::args::{Args, Flag, switch};
use crate::colors;
use crate::commands::duties::{duty_json, until_text};
use crate::commands::goals::{goal_json, print_goals};
use crate::dates;
use crate::duties::{self, Duty};
use crate::goals;
use crate::json::{self, Value};
use crate::project::{Project, write_file};
use crate::prs::{self, Pr};
use crate::terminal;
use crate::todos::{Todo, Todos, check_name, name_of, remove_todo, todo_file, todo_path};

pub const LS_FLAGS: &[Flag] = &[switch("json", None)];

fn print_rows(todos: &Todos, prs: &[Pr], indent: &str) {
    let width = todos
        .items
        .iter()
        .map(|todo| todo.name.len())
        .max()
        .unwrap_or(0);
    for todo in &todos.items {
        let notes = prs::note(&prs::of_todo(prs, &todo.name)).unwrap_or_default();
        let line = format!(
            "{indent}{}  {}",
            colors::pad(&todo.name, width),
            colors::gray(&notes)
        );
        println!("{}", line.trim_end());
    }
}

pub fn todo_json(prs: &[Pr], todo: &Todo) -> Vec<(&'static str, Value)> {
    let names: Vec<String> = prs::of_todo(prs, &todo.name)
        .iter()
        .map(|pr| pr.name.clone())
        .collect();
    vec![
        ("name", Value::str(&todo.name)),
        ("prs", Value::strings(&names)),
    ]
}

fn print_duties(duties: &[Duty], today: dates::Date) {
    let name_width = duties.iter().map(|duty| duty.name.len()).max().unwrap_or(0);
    let untils: Vec<String> = duties.iter().map(|duty| until_text(duty, today)).collect();
    let until_width = untils
        .iter()
        .map(|text| colors::width(text))
        .max()
        .unwrap_or(0);
    println!("duties:");
    for (duty, until) in duties.iter().zip(&untils) {
        let line = format!(
            "  {}  {}  {}",
            colors::pad(&duty.name, name_width),
            colors::pad(until, until_width),
            duty.title()
        );
        println!("{}", line.trim_end());
    }
}

pub fn ls(args: &Args) -> Result<(), String> {
    args.expect_positional(0, 0, "todoer ls [--json]")?;
    let project = Project::find()?;
    let todos = Todos::load(&project.root)?;
    todos.print_warnings();
    let open = prs::list(&project)?;
    let active = duties::active(duties::load(&project.root)?);
    let goals = goals::load(&project.root)?;
    let today = if active.is_empty() {
        None
    } else {
        Some(dates::today()?)
    };
    if args.has("json") {
        let items = todos
            .items
            .iter()
            .map(|todo| Value::object(todo_json(&open, todo)))
            .collect();
        let duties = today
            .map(|today| {
                active
                    .iter()
                    .map(|duty| duty_json(&project, duty, today))
                    .collect()
            })
            .unwrap_or_default();
        let goals = goals.iter().map(|goal| goal_json(&project, goal)).collect();
        let all = Value::object(vec![
            ("todos", Value::Array(items)),
            ("duties", Value::Array(duties)),
            ("goals", Value::Array(goals)),
        ]);
        println!("{}", json::stringify(&all));
        return Ok(());
    }
    if todos.items.is_empty() {
        println!("no todos");
    } else {
        print_rows(&todos, &open, "");
    }
    if let Some(today) = today {
        println!();
        print_duties(&active, today);
    }
    if !goals.is_empty() {
        println!();
        print_goals(&project, &goals);
    }
    Ok(())
}

pub const SHOW_FLAGS: &[Flag] = &[switch("json", None)];

pub fn show(args: &Args) -> Result<(), String> {
    args.expect_positional(1, 1, "todoer show <name> [--json]")?;
    let project = Project::find()?;
    let todos = Todos::load(&project.root)?;
    todos.print_warnings();
    let name = name_of(&args.positional[0]);
    let todo = todos.require(&name)?;
    let open = prs::list(&project)?;
    let text = todo.text.trim();
    if args.has("json") {
        let mut fields = todo_json(&open, todo);
        fields.push(("file", Value::str(&project.display(&todo_path(&name)))));
        fields.push(("text", Value::str(text)));
        println!("{}", json::stringify(&Value::object(fields)));
        return Ok(());
    }
    let rows = [
        ("file", vec![project.display(&todo_path(&name))]),
        ("pr", prs::names_with_comments(&prs::of_todo(&open, &name))),
    ];
    println!("{}", colors::bold(&name));
    for (key, values) in rows {
        let value = if values.is_empty() {
            colors::gray("none")
        } else {
            values.join(", ")
        };
        println!("  {}  {value}", colors::pad(&format!("{key}:"), 5));
    }
    if !text.is_empty() {
        println!();
        println!("{text}");
    }
    Ok(())
}

pub fn add(args: &Args) -> Result<(), String> {
    let usage = "todoer add <name> [text]";
    let Some(name) = args.positional.first() else {
        return Err(format!("a todo needs a name - use {usage}"));
    };
    check_name("todo", name)?;
    let project = Project::find()?;
    let _lock = project.lock()?;
    let todos = Todos::load(&project.root)?;
    if todos.get(name).is_some() || todo_file(&project.root, name).exists() {
        return Err(format!("the todo {name} exists - pick another name"));
    }
    let text = if args.positional.len() > 1 {
        args.positional[1..].join(" ")
    } else {
        terminal::read_stdin_if_piped()?
    };
    let text = text.trim();
    let content = if text.is_empty() {
        String::new()
    } else {
        format!("{text}\n")
    };
    write_file(&todo_file(&project.root, name), &content)?;
    println!("{}", project.display(&todo_path(name)));
    Ok(())
}

pub fn done(args: &Args) -> Result<(), String> {
    if args.positional.is_empty() {
        return Err("use: todoer done <name> [<name> ...]".into());
    }
    let project = Project::find()?;
    let _lock = project.lock()?;
    let names: Vec<String> = args.positional.iter().map(|arg| name_of(arg)).collect();
    let todos = Todos::load(&project.root)?;
    for name in &names {
        todos.require(name)?;
    }
    for name in &names {
        remove_todo(&project.root, name)?;
        println!("done: {name}");
    }
    Ok(())
}

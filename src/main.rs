mod areas;
mod args;
mod colors;
mod commands;
mod dates;
mod diff;
mod duties;
mod frontmatter;
mod git;
mod goals;
mod json;
mod logger;
mod pr_view;
mod project;
mod prs;
mod review;
mod terminal;
mod todos;
mod trash;
mod update;

use args::Flag;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const HELP: &str = include_str!("help.txt");

type Run = fn(&args::Args) -> Result<(), String>;

const COMMANDS: &[(&str, &[Flag], Run)] = &[
    ("ls", commands::todos::LS_FLAGS, commands::todos::ls),
    ("show", commands::todos::SHOW_FLAGS, commands::todos::show),
    ("add", &[], commands::todos::add),
    ("done", &[], commands::todos::done),
    ("skill", commands::skill::FLAGS, commands::skill::run),
];

fn dispatch(raw: &[String]) -> Result<(), String> {
    let Some(name) = raw.first().map(String::as_str) else {
        print!("{HELP}");
        return Ok(());
    };
    match name {
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        "version" | "--version" | "-V" => {
            println!("{VERSION}");
            Ok(())
        }
        "update" => update::execute(),
        "pr" => commands::pr::run(&raw[1..]),
        "duty" => commands::duties::run(&raw[1..]),
        "goal" => commands::goals::run(&raw[1..]),
        "trash" => commands::trash::run(&raw[1..]),
        _ => {
            let (_, flags, run) = COMMANDS
                .iter()
                .find(|(command, _, _)| *command == name)
                .ok_or_else(|| format!("unknown command \"{name}\" - run todoer help"))?;
            let parsed = args::parse(&raw[1..], flags, name)?;
            if parsed.has("help") {
                print!("{HELP}");
                return Ok(());
            }
            run(&parsed)
        }
    }
}

fn main() {
    terminal::stop_quietly_on_closed_pipe();
    let raw: Vec<String> = std::env::args().skip(1).collect();
    colors::init(terminal::stdout_is_terminal());
    let is_update = matches!(
        raw.first().map(String::as_str),
        Some("update" | "version" | "--version" | "-V")
    );
    let check = if is_update {
        None
    } else {
        update::start_background_check()
    };
    let code = match dispatch(&raw) {
        Ok(()) => 0,
        Err(message) => {
            logger::error(&message);
            1
        }
    };
    update::notify(check);
    std::process::exit(code);
}

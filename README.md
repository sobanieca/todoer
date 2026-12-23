Website: https://adam.sobaniec.com/todoer/

# About

- :robot: Do AI agents do your work, and do you want to give them a list of todos?
- :memo: Do you want your todos in git, next to the code that they change?
- :no_entry_sign: Do you want a tracker without an account, a server or a browser tab?
- :mag: Do you want to review the changes of an agent in the terminal, line by line?
- :package: Do you want a pull request that is one commit, which anyone can apply and change?
- :twisted_rightwards_arrows: Do you want a feature branch with its own todos, which merge with its code?
- :house: Do you want todos that are not in a project, in your home folder?
- :hourglass: Do you want an agent to do a temporary job for some days, and to clean up after it?
- :repeat: Do you want an agent to work on a big goal for hours, also after its usage limit?

`todoer` keeps the todos and the pull requests of a git project as plain files. AI agents and people
work on the todos in git worktrees, and review the pull requests on the command line. It is one
binary. It has no database, no server, no account and no settings.

todoer is not released yet. Until version `1.0.0`, any part of it can change.

## How it works

- A todo is a file `.todoer/todos/<name>.md`. The name is its id. The file exists while the work is
  open. `todoer show <name>` prints all the data of a todo.
- todoer works on any branch, also a feature branch. todoer never commits: you decide when to
  commit its changes, and when to push them.
- A pull request is a patch in `.todoer/prs/`, on the branch that it goes into. You review
  it in the terminal: comment on a line, a range of lines, a file, a folder or the whole pull
  request.
- A pull request is one commit: a submit squashes the commits of the work. A merge
  (`todoer pr apply --merge`) applies this commit to the working tree of the current branch,
  removes the pull request, and stages the changes. You commit the merge.
- The patch carries all the work, also the todos: the agent runs `todoer done` in its worktree,
  and a merge removes the todo. A feature branch merges into `main` with its todo changes.
- A pull request names no branch. Anyone can put it in a working tree with `todoer pr apply`, change
  it and update it with `-n <pr> --update`.
- Code areas show how much of a pull request changes each part of the code.
- A duty is a temporary job for a set time, for example "monitor production for error X for 7
  days". It is a local folder `.todoer/duties/<name>/` with `duty.md` and the scripts and the data of
  the job. **A duty is temporary: after its last day, todoer moves the folder to the trash,
  `~/.todoer/trash/`, and removes it from there 30 days later.**
  Keep the results that you need outside the folder.
- A long goal is a big job in small items, in a local file `.todoer/goals/<name>.md`.
  `todoer goal exec` runs the agent in a loop, one item in each run, until `status: done` in the
  front matter of the goal.
- The folder where you run todoer sets its scope. In a git repository, todoer works on the
  `.todoer/` folder of that repository. Outside a git repository, it works on `~/.todoer/`. It
  never reads other folders.

## Install

todoer is one binary for Linux and macOS (x64 and arm64) and Android (arm64, in Termux).

```sh
curl -fsSL adam.sobaniec.com/todoer/install.sh | bash
```

To install the latest release later, run:

```sh
todoer update
```

The script installs todoer to `~/.todoer/bin`, with no `sudo` needed. If that folder is not on your
`PATH`, the script asks to add it in your shell's startup file (`~/.bashrc`, `~/.zshrc`, fish's
`conf.d` or `~/.profile`). Set `TODOER_NO_MODIFY_PATH=1` to leave the file unchanged. Run as root,
the script installs to `/usr/local/bin`.

Or set your own folder with `INSTALL_DIR`:

```sh
curl -fsSL adam.sobaniec.com/todoer/install.sh | INSTALL_DIR=~/.local/bin bash
```

Or build it: `cargo build --release`, then copy `target/release/todoer` to a folder on your `PATH`.

## Start

```sh
cd ~/code/my-project
todoer skill --init        # writes the todoer skill for Claude Code, Codex and Cursor
todoer add fix-login-crash "Steps to reproduce: ..."
git add .todoer && git commit -m "Plan the auth work"
```

`todoer skill --init` writes the skill in the root of the git repository. Outside a git repository,
it writes the skill in your home folder, for all projects. Running it again replaces the skill, and
`todoer update` rewrites the skills that it wrote (see [docs/cli.md](docs/cli.md)). An agent with no
skill can run `todoer skill` to learn the workflow.

1. **Implement.** Ask an agent to implement `fix-login-crash` or a list of todos in a worktree. It makes a new branch from
   your branch, runs `todoer done fix-login-crash` there, and commits.
2. **Submit.** In the checkout of your branch, the agent runs
   `todoer pr submit --branch <its branch> -n fix-login-crash`. The pull
   request has all the commits since the work started from your branch, squashed into one commit.
   todoer writes it in your working tree. You commit it.
3. **Review.** Ask an agent to explain the patch and to add your comments with
   `todoer pr comment`. Or review in the terminal with `todoer pr show <pr>`. Then commit
   `review.md`.
4. **Update.** Ask an agent to do the comments. It makes a new worktree from your branch, runs
   `todoer pr apply <pr>` there, resolves any conflicts, does the comments and commits. Then it runs
   `todoer pr submit --branch <its branch> -n <pr> --update` in your checkout. This replaces the
   patch, moves the `base` forward and removes the review. The first work branch is not necessary
   after a submit.
5. **Merge.** On your branch, run `todoer pr apply <pr> --merge`, then commit. There is no approve
   step: a merge accepts the pull request and closes it. It stops while the review has comments. Without
   `--merge`, `todoer pr apply <pr>` only puts the changes in your working tree, for follow-up work.

The guide is at https://adam.sobaniec.com/todoer/guide.html. The commands are in
[`docs/cli.md`](docs/cli.md). The files that todoer writes are in [`docs/data.md`](docs/data.md).

## Duties

```sh
todoer duty add prod-errors --days 7 "# Monitor production for error X"
todoer ls                  # the todos, then the active duties with their last day
todoer duty done prod-errors
todoer duty rm prod-errors # moves the folder to the trash now
todoer trash               # the folders in ~/.todoer/trash/, of all scopes
todoer trash restore prod-errors  # moves it back; an expired duty gets 30 more days
todoer trash clear -c      # removes them now; without -c, only lists them
```

- `duty add` writes `.todoer/duties/prod-errors/duty.md` with `until: <last day>`. Put the scripts
  and the data of the job in that folder. git ignores the folder: a duty is local only.
- At the start of a session, an agent with the skill runs `todoer ls`. It names the active duties
  and asks you if it can work on one.
- `duty done` marks a duty as done before its last day. `ls` does not show it, and the agents do
  not ask about it. todoer keeps the folder until the last day, and then moves it to the trash.

> **A duty is temporary.** After the last day, the next todoer command moves the folder of the
> duty to the trash, `~/.todoer/trash/`, and prints a warning. This is true also when the duty is
> done. 30 days later, todoer removes the folder from the trash. git does not keep the files. Copy
> the results that you need to another folder before the last day.

## Long goals

```sh
todoer goal add migrate-auth < goal.md   # the agent writes the goal with you
todoer goal exec migrate-auth            # in a terminal or a tmux window
todoer goal show migrate-auth            # the status, the items and the end of the log
```

- The agent splits the goal into small items, each with how to check it. It writes the goal with
  `goal add`, with `command:` and `status: in-progress` in the front matter.
- `goal exec` runs the command in a loop. Each run reads `todoer goal next <name>`, does one item,
  ticks it and sets the status. After a failed run, for example at the usage limit, the loop
  waits 15 minutes and tries again.
- The loop stops on `status: done` or `status: blocked`, or after 3 runs that tick no item.
  It reads the status only from the front matter.
- git ignores `.todoer/goals/`: a goal is local only.

## Work on todoer

| Task                     | What it does                                       |
| ------------------------ | -------------------------------------------------- |
| `cargo todoer [args]`    | runs todoer from source                            |
| `cargo verify`           | runs `cargo fmt --check`, clippy and all the tests |
| `cargo update-snapshots` | accepts new CLI output in `tests/snapshots`        |

The decisions are in [`adr/`](adr/). The planned work is in [`.todoer/todos/`](.todoer/todos/). The rules for a
change are in [`AGENTS.md`](AGENTS.md).

## License

MIT. See [`LICENSE`](LICENSE).

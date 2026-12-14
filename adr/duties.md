# Duties

## Context

An agent can do a temporary job for a person, for example "monitor production for error X for 7
days". The job needs a description, scripts and data. A todo does not fit. A todo ends when the
work is done, and git keeps it. The data of a temporary job is local, and nobody needs it after
the job.

## Decision

**A duty is a local folder `.todoer/duties/<name>/` with a last day. After the last day, todoer
moves the folder to the trash, `~/.todoer/trash/`, and removes it from there 30 days later.**

- `duty.md` is the main file of the duty. Its front matter holds `until`, the last day. The other
  files of the folder are free.
- Duties are local only. `.todoer/duties/.gitignore` holds `*`. todoer does not change the root
  `.gitignore`.
- The current folder sets the scope, as for the todos: `.todoer/duties/` of the repository, or
  `~/.todoer/duties/` outside a git repository.
- A date has day accuracy, `YYYY-MM-DD`, with no hour. todoer reads today from `date +%F`,
  because the Rust standard library has no local time zone. `TODOER_TODAY` sets today for the
  tests.
- Each command that reads the scope moves the expired duties to the trash first, under
  `Project::lock`, and prints a warning for each. It reads today only when the scope has duties.
- todoer moves a folder only when `duty.md` has a valid `until` before today. A folder with no
  `duty.md` or a bad `until` stays, with a warning. A typo never moves data.
- The trash is one folder in the home folder for all scopes, so that the person finds every
  expired duty in one place. todoer writes `removed: <today>` and `from: <folder>` in `duty.md`.
  A name that is in the trash already gets `-2`, `-3` and so on. `~/.todoer/bin/` holds the
  binary, so the trash has its own name.
- A move is a `rename`. When the trash is on another file system, todoer copies the folder to a
  hidden folder in the trash, renames it, and then removes the duty folder.
- Each command that reads the scope removes the folders of the trash with `removed` more than 30
  days before today. The trash has no lock: a folder that another todoer removed first is not an
  error. A folder with no valid `removed` stays, with a warning.
- `duty rm` also moves the folder to the trash, so a wrong name never removes data. A folder
  with no `duty.md` gets a new one with `removed` and `from`.
- `trash` lists the folders in the trash. `trash clear` lists them, and removes them only with
  `-c` or `--confirm`. The trash is for all scopes, so the list shows `from`.
- `trash restore` moves a folder back to its `from`, from any folder. `from` must be an absolute
  path in `.todoer/duties/` with a valid duty name, so that a bad `from` cannot move a folder
  elsewhere. A duty folder that exists stops the restore. When `until` is before today or not
  valid, todoer sets it to today + 30 days, with a warning: else the next command moves the duty
  to the trash again.
- `duty done` writes `done: <today>` in `duty.md`. `ls` and the agents then ignore the duty. The
  folder stays until the last day, so that the person can still read the data.
- `duty add` on a duty that exists sets a new last day, removes `done` and keeps the files.

## Consequences

- The data of a duty is temporary. The person must copy the results to keep outside the folder.
  The trash gives 30 more days to get a duty back.
- Each command reads `~/.todoer/trash/` once. This costs one folder read when the trash is empty.
- git history does not keep a duty. A duty is on one machine only.
- todoer does not stop a script that runs from the folder of a removed duty.

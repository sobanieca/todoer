# Duties

## Context

An agent can do a temporary job for a person, for example "monitor production for error X for 7
days". The job needs a description, scripts and data. A todo does not fit. A todo ends when the
work is done, and git keeps it. The data of a temporary job is local, and nobody needs it after
the job.

## Decision

**A duty is a local folder `.todoer/duties/<name>/` with a last day. After the last day, todoer
removes the folder.**

- `duty.md` is the main file of the duty. Its front matter holds `until`, the last day. The other
  files of the folder are free.
- Duties are local only. `.todoer/duties/.gitignore` holds `*`. todoer does not change the root
  `.gitignore`.
- The current folder sets the scope, as for the todos: `.todoer/duties/` of the repository, or
  `~/.todoer/duties/` outside a git repository.
- A date has day accuracy, `YYYY-MM-DD`, with no hour. todoer reads today from `date +%F`,
  because the Rust standard library has no local time zone. `TODOER_TODAY` sets today for the
  tests.
- Each command that reads the scope removes the expired duties first, under `Project::lock`. It
  reads today only when the scope has duties.
- todoer removes a folder only when `duty.md` has a valid `until` before today. A folder with no
  `duty.md` or a bad `until` stays, with a warning. A typo never removes data.
- `duty done` writes `done: <today>` in `duty.md`. `ls` and the agents then ignore the duty. The
  folder stays until the last day, so that the person can still read the data.
- `duty add` on a duty that exists sets a new last day, removes `done` and keeps the files.

## Consequences

- The data of a duty is temporary. The person must copy the results to keep outside the folder.
- git history does not keep a duty. A duty is on one machine only.
- todoer does not stop a script that runs from the folder of a removed duty.

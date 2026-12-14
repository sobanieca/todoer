# todoer - Files

todoer writes plain files. A person and an agent can read all of them. todoer never commits them.
Commit them as other files.

In a git repository, the `.todoer/` folder is in the root of the repository. Outside a git
repository, it is `~/.todoer/` in the home folder. There, it has only `todos/`, `duties/` and `goals/`, and
the lock is `~/.todoer/.lock`. `~/.todoer/trash/` holds the expired duties of all scopes (see
[The trash](#the-trash---todoertrash)).

```
.todoer/
  todos/<name>.md               a todo: plain markdown, what to do
  prs/<name>/
    pr.md                       author, base, the description
    pr.patch                    the latest submit as one squashed commit, for git am
    review.md                   the review of the latest patch: the comments
  areas                         the areas of the code, with the patterns of their paths
  duties/                       local only: git ignores this folder
    .gitignore                  *
    <name>/
      duty.md                   the last day, and what the duty is
      ...                       the scripts and the data of the duty
  goals/                        local only: git ignores this folder
    .gitignore                  *
    <name>.md                   the goal: the command, the status, the items and the progress
    <name>.log                  the output of each run of goal exec
    <name>.lock                 the lock of goal exec, while it runs
```

A patch contains all the changes of the work, also in `.todoer/`, except the folder of its own
pull request. `pr submit` writes the folder of a pull request in the working tree of the branch
that it goes into. `merge` and `close` remove the folder. git history keeps it after you commit it.

## A todo - `.todoer/todos/<name>.md`

```markdown
What to do and how to check it. Images are plain markdown links.
```

- The name matches `^[a-z0-9-]+$`. It is the id and the title. The folder has no subfolders.
- The file is plain markdown. todoer reads no fields from it. A todo has no assignee and no state.
- The file exists only while the work is open. `todoer done` and `todoer pr apply --merge` remove
  it.
- todoer reads only the `*.md` files in `.todoer/todos/`.

## A duty - `.todoer/duties/<name>/`

```markdown
---
until: 2026-12-18
done: 2026-12-14
---
# Monitor production for error X

What the duty is, when to run each script, what each data file holds.
```

- A duty is temporary. **After the last day in `until`, the next todoer command moves the
  folder to the trash, `~/.todoer/trash/`.** 30 days later, todoer removes it from the trash. git
  ignores the folder, so git history does not keep it.
- The name of the folder matches `^[a-z0-9-]+$`, as for a todo.
- `until` is the last day of the duty, `YYYY-MM-DD`, in the local time zone.
- `done` is the day of `todoer duty done`. A duty with `done` is not active: `todoer ls` does not
  show it. todoer keeps the folder until the last day, as for an active duty.
- The first heading of the body is the title of the duty.
- `duty.md` uses paths relative to the folder of the duty. The other files of the folder are free.
- todoer keeps a folder with no `duty.md` or with a bad `until`, and prints a warning.

## The trash - `~/.todoer/trash/`

```
~/.todoer/trash/
  prod-errors/                  an expired duty, with all its files
  prod-errors-2/                an expired duty with the same name, from another day or scope
```

```markdown
---
until: 2026-12-18
removed: 2026-12-19
from: /home/me/code/shop/.todoer/duties/prod-errors
---
# Monitor production for error X
```

- The trash is one folder for all scopes, in the home folder. It is local only.
- When a duty expires, todoer moves its folder to the trash and prints a warning. `duty rm`
  also moves the folder to the trash. todoer writes in `duty.md` the day of the move, `removed`,
  and the folder that it came from, `from`. A folder with no `duty.md` gets a new one.
- If the trash has a folder with the same name, todoer adds `-2`, `-3` and so on to the name.
- todoer removes a folder from the trash when `removed` is more than 30 days before today. A
  duty removed on 2026-12-19 stays in the trash until 2027-01-18.
- todoer keeps a folder in the trash with no `duty.md` or with a bad `removed`, and prints a
  warning.
- `todoer trash restore <name>` moves a folder back to `from`, and removes `removed` and `from`.
  When `until` is before today or not valid, it sets `until` to today + 30 days.
  `todoer trash clear --confirm` removes all the folders of the trash now.

## A goal - `.todoer/goals/<name>.md`

```markdown
---
command: claude -p --permission-mode auto "Run 'todoer goal next migrate-auth' and do what it says"
status: in-progress
---
# Goal
Move the login to the new auth service. Do not change the database.

## Done when
- [ ] The tests pass, and a login with the new service works end to end.

## Items
- [x] Add the client of the auth service. Check: its unit tests pass.
- [ ] Add the token refresh endpoint. Check: the endpoint test passes.

## Progress
- 2026-12-11 Add the client of the auth service (commit 3f2a1c9).

## Decisions
- 2026-12-11 Keep the old session cookie name, so that users stay logged in.

## Blocked
```

- The name matches `^[a-z0-9-]+$`, as for a todo. Goals are local only: git ignores the folder.
- `command` is the agent command of one run. `goal exec` runs it with `sh -c` in the root of the
  scope.
- `status` is `in-progress`, `done` or `blocked`. The agent sets it at the end of a run. `goal exec`
  reads only this field, never a status in the text.
- The `- [ ]` and `- [x]` lines under `## Items` are the items. Each item must fit in one run and
  must say how to check it.
- The other parts are for the agent and the person: Progress has one line for each done item,
  Decisions has the choices that the runs made alone, and Blocked has what needs the person.
- `<name>.log` has a line `=== run <number> <date> <time>` before the output of each run.

## A pull request - `pr.md`

```markdown
---
author: you@example.com
base: 3f2a91c0d8e6b3c7a1d2e4f5a6b7c8d9e0f1a2b3
---

What changed and why.
```

- The name of the folder matches `^[a-z0-9-]+$`. It is the id and the title of the pull request.

- `base` is the merge base of the latest submit. `pr.md` does not name a branch. The pull request
  goes into the branch that holds the folder. It does not need the branch of the work.
- The body is the description, from `-m`. `--update` writes the whole file again. It copies the
  description of the old file when `-m` is not given.
- `pr.md` does not list the todos. The todos of the pull request are the todo files that
  `pr.patch` removes.

## A review - `review.md`

```markdown
### c1 `src/cli/args.rs:42` sobanieca@gmail.com

>     let b = 2;

Use the constant.

### c2 `src/old.rs` sobanieca@gmail.com

Rename the file to lib.rs.

### c3 pr sobanieca@gmail.com

Add a test.
```

- The review is for the latest patch. `todoer pr submit --update` removes the file. git history
  keeps it.
- `todoer pr comment` writes the file. It does not commit it. Commit it when the review is done.
- There is no verdict. A merge accepts the pull request.
- A comment header has the id, the target in backticks (or `pr`) and the author.
- A line comment keeps the text of its lines, after `>`.

# todoer - Commands

The current folder sets the scope of todoer:

- In a git repository, todoer reads and writes the `.todoer/` folder in the root of the repository,
  in any checkout and on any branch. This is true also when the folder does not exist yet.
- Outside a git repository, todoer reads and writes `~/.todoer/` in the home folder.

todoer never reads the `.todoer/` folder of another repository or of a subfolder. The trash of the
expired duties, `~/.todoer/trash/`, is the only folder for all scopes. todoer does not know
a main branch, and it has no settings file. todoer never commits: you decide when to commit its
changes.

For the workflow from a new todo to a merge, read the [guide](https://adam.sobaniec.com/todoer/guide.html).

## Todos

| Command                                    | Does                                      |
| ------------------------------------------ | ----------------------------------------- |
| `todoer ls [--json]`                       | lists the todos, the active duties and the goals |
| `todoer show <name> [--json]`              | prints all the data of a todo             |
| `todoer add <name> [text]`                 | adds the todo `.todoer/todos/<name>.md`   |
| `todoer done <name>...`                    | removes the todos                         |

- A todo command changes the files of the current checkout, on any branch. It does not commit.
  You decide when to commit those changes.
- A command that takes a name also takes the path of the todo file, for example
  `.todoer/todos/fix-login.md`.
- A todo has no assignee and no state. To split the work between people, keep the list of who
  does which todo outside todoer.
- `ls` shows each open pull request that removes the todo: `pr: <name>`, with the number of
  comments. `--json` adds the field `prs`.
- `ls` also lists the active duties and the goals of the scope (see [Duties](#duties) and
  [Long goals](#long-goals)). `ls --json` prints an object with three arrays: `todos`, `duties`
  and `goals`.
- `show` prints the file, the open pull requests and the text of the todo. `--json` adds `file` and `text` to the fields of `ls --json`.
- `add` refuses a bad name and prints a correct name. When there is no text and stdin is
  not a terminal, `add` reads the text from stdin.
- `done` removes the todo files. Run it in the work, before the submit: then the patch of the
  pull request removes the todos (see [Pull requests](#pull-requests)).
- To rename a todo, run `git mv` on the file.
- There is no `dropped` status. To drop a todo, run `todoer done`. git history keeps the file.
- Every command that reads all the todos prints a warning for a bad name.

### Todos in the home folder

Outside a git repository, `add`, `ls`, `show` and `done` use `~/.todoer/todos/`. Use them for
todos that are not in a project. Every folder outside a git repository gives the same todos. The
`pr` commands stop with an error there.

```
$ cd ~ && todoer add pay-taxes
~/.todoer/todos/pay-taxes.md
$ cd /tmp && todoer ls
pay-taxes
```

To see the todos of a project, go to the folder of the project.

## Duties

A duty is a temporary job for a set time, for example "monitor production for error X for 7
days". A todo ends when the work is done. A duty ends at its last day.

> **A duty is temporary.** After the last day of a duty, the next todoer command moves its
> folder to the trash, `~/.todoer/trash/`, and prints a warning. 30 days later, todoer removes the
> folder from the trash. This is true also for a duty that is done. git does not keep the files.
> Copy the results that you need to a folder outside `.todoer/duties/`.

| Command                                                    | Does                                          |
| ---------------------------------------------------------- | --------------------------------------------- |
| `todoer duty add <name> (--days N \| --until YYYY-MM-DD) [text]` | adds the duty `.todoer/duties/<name>/`, or sets a new last day |
| `todoer duty show <name>`                                  | prints the folder, the last day, the state, the files and `duty.md` |
| `todoer duty done <name>...`                               | marks the duties as done                      |
| `todoer duty rm <name>...`                                 | moves the folders of the duties to the trash now |
| `todoer trash`                                             | lists the folders in the trash                |
| `todoer trash restore <name>...`                           | moves the folders back to their duty folders  |
| `todoer trash clear [-c \| --confirm]`                     | lists the trash; with `--confirm`, removes its folders now |

- A duty is a folder with `duty.md` and the files of the job, such as scripts and data. There is
  no command to add a file. Copy or write the files into the folder that `duty add` prints.
- Duties are local only. todoer writes `.todoer/duties/.gitignore` with `*`, so git ignores the
  duties. A pull request does not carry them.
- In a git repository, the duties are in `.todoer/duties/` of the repository. Outside a git
  repository, they are in `~/.todoer/duties/`.
- A date has day accuracy: `YYYY-MM-DD`. todoer reads today from `date +%F`, in the local time
  zone.
- `--until 2026-12-18` gives the last day. The duty is active on 2026-12-18. The first todoer
  command on 2026-12-19 or later moves it to the trash. `--days N` sets the last day to today + N. `--days 0`
  sets it to today. A last day before today is an error.
- A new duty needs a text: what the duty is, when to run each script and what each data file
  holds. The text can come on stdin. The first heading of the text is the title that `ls` shows.
- For a duty that exists, `duty add` sets the new last day and makes the duty active again. With
  a text, it also replaces the text of `duty.md`. It keeps the other files.
- `duty done` marks a duty as done before its last day. It writes `done: <today>` in `duty.md`.
  `ls` and `ls --json` do not show a duty that is done, and the agents do not ask about it.
  `duty show` still shows it. todoer keeps the folder until the last day, then moves it to the
  trash. To make the duty active again, run `duty add` with a new last day. To move the folder
  to the trash now, run `duty rm`.
- Each todoer command that reads the scope moves the expired duties to the trash first. It prints
  a warning on stderr for each duty:
  `warning: moved the expired duty prod-errors (3 files) to ~/.todoer/trash/prod-errors/ - todoer removes it from the trash after 2027-01-18`.
- todoer moves a folder only when `duty.md` has a valid `until` date before today. It keeps a
  folder with no `duty.md` or with a bad `until`, and prints a warning. A typo never moves data.
- The trash is one folder for all scopes. todoer writes `removed: <today>` and `from: <folder>` in
  `duty.md` of the moved folder. If the trash has a folder with the same name, todoer adds `-2`,
  `-3` and so on.
- Each todoer command that reads the scope also removes the folders of the trash with `removed`
  more than 30 days before today. To get a duty back before that, run `trash restore`.
- `trash` lists the folders in the trash, of all scopes. For each folder, it prints the last day
  in the trash, the title and the folder that it came from.
- `trash restore <name>` moves a folder of the trash back to the folder in its `from`, from any
  folder. It removes `removed` and `from` from `duty.md`. When the last day is before today, or
  is not valid, it sets the last day to today + 30 days and prints a warning:
  `warning: the duty backup ended on 2026-12-12 - todoer set its last day to 2027-01-13`. It stops
  with an error when a duty folder with that name exists.
- `trash clear` lists the folders in the trash and changes nothing. `trash clear --confirm` (or
  `-c`) removes all the folders of the trash now.
- todoer does not stop a script that still runs from the folder of a duty. Write a script that
  runs for a long time so that it stops after the last day.

```
$ todoer duty add prod-errors --days 7 "# Monitor production for error X"
.todoer/duties/prod-errors/
$ todoer ls
fix-login

duties:
  prod-errors  until 2026-12-18 (7 days left)  Monitor production for error X
$ todoer duty done prod-errors
done: prod-errors - todoer moves the folder to the trash after 2026-12-18
$ todoer trash
trash ~/.todoer/trash/:
  backup  kept until 2027-01-12 (29 days left)  Watch the backup
          from ~/code/shop/.todoer/duties/backup
$ todoer trash clear
trash ~/.todoer/trash/:
  backup  kept until 2027-01-12 (29 days left)  Watch the backup
          from ~/code/shop/.todoer/duties/backup

run todoer trash clear --confirm to remove 1 folder now
$ todoer trash restore backup
restored backup to ~/code/shop/.todoer/duties/backup/ (1 file)
warning: the duty backup ended on 2026-12-12 - todoer set its last day to 2027-01-13
```

## Long goals

A long goal is a big job that an agent does with no person to watch it, also through the usage
limits of the agent. `todoer goal exec` starts the agent again and again, one small item in each
run, until the goal is done.

| Command                                  | Does                                                          |
| ---------------------------------------- | ------------------------------------------------------------- |
| `todoer goal add <name> [text]`          | writes the goal `.todoer/goals/<name>.md`                     |
| `todoer goal exec <name> [--quiet]`      | runs the command of the goal in a loop, and prints the progress |
| `todoer goal next <name>`                | prints the rules of one run and the goal file, for the agent  |
| `todoer goal show <name>`                | prints the status, the items, the goal file and the end of the log |
| `todoer goal rm <name>...`               | removes the goals and their logs                              |

- Goals are local only. todoer writes `.todoer/goals/.gitignore` with `*`, so git ignores the
  goals. todoer does not change the root `.gitignore` or `.git/info/exclude`.
- In a git repository, the goals are in `.todoer/goals/` of the repository. Outside a git
  repository, they are in `~/.todoer/goals/`.
- The text of `goal add` can come on stdin. It needs a front matter with `command:`, the agent
  command of one run. The agent writes it, so the loop works with every agent CLI:
  `command: claude -p --permission-mode auto "Run 'todoer goal next <name>' and do what it says"`.
- `status:` in the front matter is `in-progress`, `done` or `blocked`. `goal add` writes
  `status: in-progress` when the text has no status. `goal exec` reads only this field. A
  "STATUS: DONE" in the text of the goal does not stop the loop.
- The `- [ ]` and `- [x]` lines under `## Items` are the items. They give the progress, for
  example `10/20 (50%)`. The first `- [ ]` line is the next item.
- `goal exec` runs the command with `sh -c` in the root of the repository, or in the home folder
  outside a git repository. Run it in a terminal or in a tmux window: it runs for hours.
  - After a run that succeeds, it waits 30 s. After a run that fails, it waits 15 min, because
    the cause is usually the usage limit.
  - After each run, it reads the front matter again. It stops on `status: done` (exit 0), on
    `status: blocked` (exit 1), and after 3 successful runs in a row that tick no item
    ("stalled", exit 1).
  - A missing status, an unknown value or a file with no front matter stops the loop (exit 1).
    The message names the problem.
  - Ctrl+C stops the loop. The next run finishes the item that the stop cut off.
  - It holds a lock on the goal, `.todoer/goals/<name>.lock`. A second `goal exec` of the same
    goal stops with an error. `ls` and `goal show` show this goal as `running`.
  - It appends the output of each run to `.todoer/goals/<name>.log`. `--quiet` does not print the
    output of the agent.
- `goal next` prints the rules of one run, then the goal file. The agent runs it at the start of a
  run. Outside a git repository, the rules have no git steps. `todoer update` changes the rules.
- `goal rm` stops with an error while `goal exec` runs the goal.

```
$ todoer goal exec migrate-auth
goal migrate-auth: 9/20 (45%) in-progress
[14:02] run 12 - next item: Add the token refresh endpoint
  <the output of the agent>
[14:31] run 12 ended (exit 0, 29m) - ticked 1 item - 10/20 (50%)
[14:40] run 13 failed (exit 1, 8m) - retry at 14:55
[16:10] DONE - 20/20 in 14 runs, 2h08m
$ todoer ls
fix-login

goals:
  migrate-auth  100% (20/20)  done
```

## Pull requests

| Command                                                                                   | Does                                                  |
| ----------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| `todoer pr submit --branch b -n name [-m text] [--update]`                  | writes the commits of `b` as a pull request into the current branch |
| `todoer pr ls [--json]`                                                     | lists the pull requests of the current checkout       |
| `todoer pr apply <pr>`                                                      | applies the patch to the working tree, no commit      |
| `todoer pr apply <pr> --merge`                                              | merges the pull request into the working tree          |
| `todoer pr close <pr>`                                                      | removes a pull request without a merge                |

A `<pr>` is the name or the path of the folder.

- Run `submit` in the checkout of the branch that the pull request goes into. `--branch` names
  the branch of the work. For example, check out `main` and run
  `todoer pr submit --branch fix-login -n fix-login`.
- `submit` takes the commits of `--branch` after the merge base with the current branch. This is
  all the work since `--branch` started from the current branch. Commits that change only the
  folder of the pull request do not count.
- `submit` squashes these commits into one commit in `pr.patch`. The author is you. The
  message is `todoer: merge <name>`. The messages of the commits of the work are not used.
- `submit` writes `.todoer/prs/<name>/` in the working tree of the current checkout. It does not
  commit. It prints the git command that commits the folder. Commit and push the folder, so that
  other people see the pull request.
- `--branch` is necessary on each submit. It must be a local branch, and not the current branch.
- When `--branch` is checked out in a worktree, `submit` stops while that worktree has changes
  that are not committed. Commit the work first.
- The name of the folder is the id and the title of the pull request, as for a todo. `-n` gives
  the name. `-n` is necessary: todoer does not make a name. When the current checkout has an open
  pull request with that name, `submit` stops and names `-n <pr> --update`.
- The patch holds all the changes of the work, also the changes in `.todoer/`: new todos,
  changed todos, removed todos, `.todoer/areas` and the folders of other pull requests. Only the
  folder of the pull request itself, `.todoer/prs/<name>/`, is not in the patch.
- The todos of a pull request are the todos that its patch removes. Run `todoer done <name>` in
  the work and commit it. `submit`, `pr ls --json`, `pr show` and `ls` show these todos.
- A pull request keeps only the patch of its latest submit. `-n <pr> --update` replaces the patch
  and the diff of `<pr>`, and removes the review. git history keeps the old patch and the old
  review. The branch of the work can have any name: `-n` finds the pull request.
- A submit without `--update` does not change an open pull request. It stops and names
  `-n <pr> --update`. Do what the comments ask first. todoer does not check the comments.
- A pull request does not need the branch of the work after the submit. You can remove that
  branch and its worktree.
- To continue a pull request, make a new branch from the branch that holds it, and run
  `todoer pr apply <pr>` on the new branch (see [Apply](#apply)). Then update with
  `-n <pr> --update` in the checkout that holds the pull request. todoer does not make the branch
  or the worktree.
- The `base` of a submit is the merge base of `--branch` with the current branch. Thus an update
  from a new branch moves the `base` forward.
- `--update` writes the whole pull request again, as for a new one. `-m` replaces the
  description. Without `-m`, the update copies the old description, and says so.
- `ls` lists the pull requests of the current checkout, with the number of comments and the
  author.

### Apply

`pr apply` has two jobs:

- Without `--merge`, it is for follow-up work. It puts the changes in the working tree, and the
  pull request stays open. Use it to run the code, or to continue the work of the pull request.
- With `--merge`, it closes the pull request with a merge. See [Merge](#merge).

To run the code of a pull request, or to continue its work, make a new branch from the branch
that holds the pull request. Then run `todoer pr apply <pr>`.

- `apply` puts the changes of the patch in the working tree and in the index. It does not commit.
- `apply` stops when the current checkout has changes that are not committed. Changes in the
  folder of the pull request do not count.
- `apply` uses `git apply --3way`. When the branch moved after the `base` of the patch and a
  change conflicts, `apply` writes conflict markers in the files and names them. Resolve the
  conflicts, run `git add` on the files, then commit.
- When the patch does not apply for another reason, nothing changes. An example is a file that
  git does not track at the path of a new file.
- A three-way merge needs the `base` commit of the pull request. A shallow clone can lack it. Then
  `apply` and `apply --merge` stop and tell you to run `git fetch --unshallow`.
- To update the pull request, commit your changes. Then check out the branch that the pull
  request goes into, and run `todoer pr submit --branch <your branch> -n <pr> --update`. `apply`
  prints this command with the current branch. The update replaces the pull request. Its new
  `base` is the commit where your branch starts.
- `apply` removes the todos of the pull request by name, and stages the removal, as `--merge`
  does.
- Without `--merge`, `apply` does not read the review and does not remove the pull request.

### Merge

There is no approve step. To accept a pull request, merge it. Run `todoer pr apply <pr> --merge`
in the checkout of the branch that the pull request goes into. `submit` already put the folder
there. A merge closes the pull request.

- `--merge` stops when the review has a comment. A comment is resolved when
  `pr submit --update` removes the review.
- When the changes of the patch are already on the current branch, for example after a git merge
  of the branch, `--merge` does not apply the patch again.
- Else `--merge` first tries the patch on a copy of the git index. When it applies, it runs
  `git apply --3way`. A base that moved is not a problem while the patch applies. When the patch
  does not apply, nothing changes. Then update the pull request: make a new branch from the
  current branch, run `todoer pr apply <pr>` on it, resolve the conflicts and commit. Then run
  `todoer pr submit --branch <the new branch> -n <pr> --update` and merge again.
- `git apply` leaves out the todo files that the patch removes. `--merge` removes these todos by
  name. Thus an edit of a todo on the current branch does not stop the merge.
- Then `--merge` removes the folder of the pull request. It stages all these changes with
  `git add`. It does not commit.
- `--merge` prints the commit command: `git commit -m "todoer: merge <pr>"`. Other staged changes
  go into this commit too, so stage nothing else before a merge.
- `close` removes the folder without a merge. The todos stay. It does not commit.

### Commits

todoer never commits. You decide when to commit the changes, and what goes into each commit.
`submit`, `apply --merge` and `close` print the git command that commits their change. Commit and
push the todos, a pull request and a review, so that other people see them. todoer never pushes.

## Review

| Command                                                    | Does                                       |
| ---------------------------------------------------------- | ------------------------------------------ |
| `todoer pr show <pr> [--summary] [-a area,...] [-x area,...]` | the summary and the diff of all the files |
| `todoer pr show <pr> file... [--context N] [--lines 40-80]` | the diff of these files only            |
| `todoer pr comment <pr> [target] [text]`                   | adds a comment to `review.md`              |

- Review in the checkout of the branch that the pull request goes into. The folder is there.
- `show` prints the summary first: the files, the comment counts and the areas. Then it prints
  the diff with the comments. `--summary` prints only the summary.
- With files, `show` prints only the diff of these files, with no summary.
- The diff shows the old and the new line numbers. `--context N` reads the old file from the base
  and shows `N` more lines around each change. `--lines 40-80` shows only these new lines.
- Colors and `$PAGER` are on only when the output is a terminal. `NO_COLOR` turns colors off.
- The review, `review.md`, is for the latest patch only. `todoer pr submit --update` removes it,
  and the next review starts with no comments.
- `comment` writes `review.md` and does not commit it. When the review is done, commit it:
  `git add .todoer/prs/<pr>/review.md && git commit -m "Review <pr>" -- .todoer/prs/<pr>/review.md`.
- There is no verdict. To accept the pull request, merge it with `pr apply --merge`. To ask for changes, commit the review
  and ask an agent to do the comments and run `pr submit --update`.
- With one argument after `<pr>`, `comment` uses it as a target when it names a line, a file or a
  folder of the diff. Then it reads the text from stdin. Else the argument is the text of a comment
  on the whole pull request.

| Target          | Means                                      |
| --------------- | ------------------------------------------ |
| `src/a.rs:42`   | line 42 of the new version                 |
| `src/a.rs:40-45`| lines 40 to 45 of the new version          |
| `src/a.rs:old:12` | line 12 of the old version, a removed line |
| `src/a.rs`      | the whole file                             |
| `src/cli/`      | the whole folder                           |
| none            | the whole pull request                     |

A new line can be any line of any file in the new version: a file of the pull request, or a file
of the base that the pull request does not change. Use this to point to code that must change too.
An old line must be in the diff. `pr show` shows a line outside the changes with two lines
around it, and `pr show --summary` lists the files that the pull request does not change, with their
comments.

### Review with an agent

Review a pull request by talking with an agent. The agent reads the patch with `pr show`, and
adds the comments that you ask for with `pr comment`. Then commit the review.

## Code areas

An area is a named part of the code. `.todoer/areas` gives each area its paths:

```
# the last pattern that matches a path wins
security: /src/api/auth
tests: /tests
e2e-tests: /tests/e2e
unit-tests: *.test.js *_test.go
docs: /docs/ *.md
```

- Each line is `<area>: <pattern>...`. Lines that start with `#` are comments.
- The patterns use the gitignore rules. The last pattern that matches a path gives its area.
  Thus put the general areas first and the specific areas after them.
- A pattern with no `/` matches the file name in each folder. `unit-tests: *.test.js` puts
  `src/api/auth/login.test.js` in `unit-tests`, because its line comes after `security`.
- `pr show` shows each area that the pull request changes, with the number of
  files and lines. `(no area)` counts the files that no pattern matches.
- For a renamed file, the areas of the old and the new path count.
- When `.todoer/areas` is missing, the summary shows no areas.
- `-a security,e2e-tests` (`--area`) shows only the files in these areas.
- `-x e2e-tests,unit-tests` (`--exclude`) hides the files in these areas. The files with no area
  stay.
- `pr show` takes `-a` and `-x`. You can use the two together. Give the
  names with commas, or give the option more than one time. An unknown name is an error.
- A renamed file stays when one of its areas is shown.

## Other commands

| Command                   | Does                                               |
| ------------------------- | -------------------------------------------------- |
| `todoer skill [--init]`   | prints the agent workflow, or writes it as a skill |
| `todoer update`           | installs the latest release                        |
| `todoer help`             | prints the help                                    |
| `todoer version`          | prints the version                                 |

`skill --init` writes `.claude/skills/todoer/SKILL.md` and `.agents/skills/todoer/SKILL.md`. In a
git repository, it writes them in the root of the repository, also from a subfolder. Outside a git
repository, it writes them in the home folder (`~/.claude/skills/todoer/` and
`~/.agents/skills/todoer/`), so that the agents read the skill in all projects. When a file exists,
it replaces it.

The skill files have a `Generated by` line, and `todoer update` rewrites them with the skill of the
new version and lists the files it changed: the skill in the root of the git repository of the
current folder, or (outside a repository, or when the repository has none) the one in the home
folder. Run `todoer skill --init` in other repositories to update them. Delete the `Generated by` line to keep your own changes.

When the reader of the output closes the pipe, for example `head` in `todoer ls | head -3`, todoer
stops with no error message, like other command line tools.

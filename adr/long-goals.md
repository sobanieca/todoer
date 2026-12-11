# Long goals

## Context

A person wants an agent to do a big goal with no person to watch it, for some hours. The usage
limit of the agent stops a run. The next run after the reset must continue the work. Before, the
`long-goal` skill wrote `GOAL.md` and a shell loop `goal-loop.sh` in each project. The loop looked
for `STATUS: DONE` in the text with `grep`. A "STATUS: DONE" in the goal text or in a decision
could stop the loop too early, and an agent could change the line by mistake.

## Decision

**A goal is a local file `.todoer/goals/<name>.md`. `todoer goal exec` runs the agent command of
the goal in a loop. Only `status:` in the front matter stops the loop.**

- The front matter holds `command`, the agent command of one run, and `status`: `in-progress`,
  `done` or `blocked`. The agent writes the command, so the loop works with every agent CLI.
- `goal exec` reads the status with the front matter parser. It never reads a status from the
  text. A missing status, an unknown value or a file with no front matter stops the loop, with a
  message. A typo never makes the loop run forever.
- The `- [ ]` lines under `## Items` count the progress. After 3 successful runs in a row that tick
  no item, the loop stops as stalled.
- After a run that succeeds, the loop waits 30 s. After a run that fails, it waits 15 min, because
  the cause is usually the usage limit.
- `goal next` prints the rules of one run and the goal file. The rules are in the binary, so
  `todoer update` changes them in every project. Outside a git repository, the rules have no git
  steps.
- Goals are local only. `.todoer/goals/.gitignore` holds `*`. todoer does not change the root
  `.gitignore` or `.git/info/exclude`.
- The current folder sets the scope, as for the todos: `.todoer/goals/` of the repository, or
  `~/.todoer/goals/` outside a git repository. The command runs in the root of the scope.
- `goal exec` holds an operating system lock on `<name>.lock`. The lock ends with the process, also
  after Ctrl+C, so it is never stale. `ls` shows a goal with a held lock as `running`.
- The time of day comes from `date +%H:%M`, once, as today comes from `date +%F`. `TODOER_NOW` and
  `TODOER_GOAL_WAITS` set the time and the waits for the tests.

## Consequences

- A project needs no copy of `GOAL.md` and `goal-loop.sh`. The `long-goal` and `long-goal-status`
  skills are part of the todoer skill.
- git history does not keep a goal. Decisions that must stay go to the ADRs or the docs of the
  project.
- `goal exec` runs in the foreground. The person starts it in a terminal or a tmux window.

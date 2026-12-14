# The current folder sets the scope

## Context

Outside a git repository, `todoer ls` searched the current folder and its subfolders for projects
with todos. The other commands stopped with an error. A person had no place for todos that are not
in a project. The search also made the scope of `ls` different from the scope of the other
commands.

## Decision

**todoer works on one `.todoer/` folder. The current folder selects it.**

- In a git repository, todoer uses `.todoer/` in the root of the repository. This is true also
  when the folder does not exist yet. todoer does not go to the home folder from a repository.
- Outside a git repository, todoer uses `~/.todoer/` in the home folder, from every folder.
- No command reads the `.todoer/` folder of another repository or of a subfolder. The only
  folder for all scopes is the trash of the expired duties, `~/.todoer/trash/` (see `duties.md`).
- Outside a git repository, `add`, `ls`, `show` and `done` work. The `pr` commands stop with an
  error. The lock is `~/.todoer/.lock`.
- Outside a git repository, todoer prints the paths of the files with `~/`.

## Consequences

- To work on the todos of a project, the person goes to the folder of the project.
- There is no list of the todos of all projects.
- Todos that are not in a project are in `~/.todoer/todos/`. git does not keep them.

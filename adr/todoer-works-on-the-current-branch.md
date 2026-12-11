# todoer works on the current branch and knows no main branch

## Context

todoer committed every pull request, every merge and every verdict on the main branch, in the main
checkout. The person had to keep the main branch checked out there, and `todoer.json` had to name
the main branch. A person who works on a feature branch, with agents on branches of that feature
branch, could not use todoer there.

## Decision

**todoer reads and writes the `.todoer/` folder of the current checkout, on any branch. It has no
main branch, no main checkout and no settings file.**

- No command commits (see [todoer-never-commits](todoer-never-commits.md)).
- `pr submit` writes the pull request into the branch that is checked out. `--branch` names the
  branch of the work.
- The git commands read the diff and the patch of a submit, and the old file for a review.
  `pr apply` also applies the patch.
- A lock file `todoer.lock` in the git common folder lets one todoer command write at a time.
- Outside a git repository, todoer uses the home folder (see
  [the-current-folder-sets-the-scope](the-current-folder-sets-the-scope.md)).

## Consequences

- A pull request can go into any branch, also a feature branch. The pull requests of a feature
  branch stay on that branch.
- To submit into a branch, the person checks out that branch first.

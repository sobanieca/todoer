//! End to end tests: run the `todoer` binary in a temporary git repository and compare the output
//! with the snapshots in `tests/snapshots`.

mod support;

use support::Session;

fn commit(s: &Session, message: &str) {
    s.quiet(&format!("git add -A && git commit -q -m \"{message}\""));
}

fn worktree(s: &Session, branch: &str) -> std::path::PathBuf {
    s.quiet(&format!("git worktree add -q -b {branch} ../{branch} main"));
    s.path(branch)
}

#[test]
fn help_and_errors() {
    let mut s = Session::new("help");
    s.run("todoer help");
    s.run("todoer nope");
    s.run("todoer ls --nope");
    s.run("todoer pr");
    s.run("todoer pr nope");
    s.run("todoer pr show --help");
    s.run("todoer pr apply x --no-commit");
    s.run("todoer done");
    s.run("cd .. && todoer ls");
    s.assert_snapshot("help_and_errors");
}

#[test]
fn todos() {
    let mut s = Session::new("todos");
    s.run("todoer add port-cli-parser 'Parse the arguments.'");
    s.run("todoer add port-config");
    s.run("echo 'From stdin.' | todoer add release-v1");
    s.run("todoer add port-cli-parser");
    s.run("todoer add");
    s.run("todoer add Fix_Login");
    s.run("todoer add x -l label");
    s.note_file(".todoer/todos/port-cli-parser.md");
    s.note_file(".todoer/todos/release-v1.md");
    s.write(".todoer/todos/notes.txt", "Not a todo.\n");
    s.write(".todoer/todos/drafts/old.md", "Not a todo.\n");
    s.run("todoer ls");
    s.run("todoer ls --json");
    s.run("todoer ls --mine");
    s.run("todoer show port-cli-parser");
    s.run("cd .todoer/todos && todoer show port-cli-parser.md --json");
    s.run("todoer show missing");
    s.run("todoer claim port-config");
    s.run("todoer show");
    s.run("todoer edit port-config");
    s.run("todoer labels");
    s.run("todoer check");
    s.run("todoer mv port-config config-file");
    s.run("todoer done port-cli-parser");
    s.run("todoer ls");
    s.write(".todoer/todos/Bad.md", "A bad name.\n");
    s.run("todoer ls");
    s.run("git status --short && git log --format=%s");
    s.assert_snapshot("todos");
}

#[test]
fn todos_in_home_outside_a_repository() {
    let mut s = Session::new("home");
    s.quiet("todoer add fix-login");
    s.quiet("mkdir -p ../work/api && cd ../work/api && git init -q && todoer add add-rate-limit");
    s.quiet("mkdir -p ../notes/old ../empty && cd ../empty && git init -q");
    s.run("cd .. && todoer add buy-milk 'Two bottles.'");
    s.run("cd ../notes/old && todoer add pay-taxes");
    s.run("cd .. && todoer ls");
    s.run("cd ../home && todoer ls --json");
    s.run("cd ../notes/old && todoer show buy-milk");
    s.run("todoer ls");
    s.run("cd ../empty && todoer ls");
    s.run("cd ../work/api && todoer ls");
    s.run("cd .. && todoer pr ls");
    s.run("cd .. && todoer done buy-milk && todoer ls");
    s.run("cd .. && ls -A home/.todoer home/.todoer/todos");
    s.assert_snapshot("todos_in_home_outside_a_repository");
}

#[test]
fn duties() {
    let mut s = Session::new("duties");
    s.run("todoer duty add prod-errors --days 7 '# Monitor production for error X\n\nRun check.sh each hour.'");
    s.write(".todoer/duties/prod-errors/check.sh", "echo check\n");
    s.write(".todoer/duties/prod-errors/data/known.json", "[]\n");
    s.run("echo '# Watch the backup' | todoer duty add backup --until 2026-12-12");
    s.run("todoer duty add last --days 0 '# One day only'");
    s.note_file(".todoer/duties/prod-errors/duty.md");
    s.run("todoer duty add new-one --days 3");
    s.run("todoer duty add new-one 'No last day.'");
    s.run("todoer duty add new-one --days 3 --until 2026-12-14 'Both.'");
    s.run("todoer duty add new-one --until 2026-13-01 'Bad date.'");
    s.run("todoer duty add new-one --until 2026-12-10 'In the past.'");
    s.run("todoer duty add new-one --days x 'Not a number.'");
    s.run("todoer duty add New_One --days 1 'Bad name.'");
    s.run("todoer duty add");
    s.run("todoer duty nope");
    s.run("todoer ls");
    s.run("todoer add fix-login && todoer ls");
    s.run("todoer ls --json");
    s.run("todoer duty show prod-errors");
    s.run("todoer duty show missing");
    s.run("todoer duty add prod-errors --until 2026-12-20");
    s.run("ls -R .todoer/duties/prod-errors && head -3 .todoer/duties/prod-errors/duty.md");
    s.run("todoer duty add prod-errors --days 2 '# Monitor production for error Y'");
    s.note_file(".todoer/duties/prod-errors/duty.md");
    s.run("todoer duty done backup");
    s.note_file(".todoer/duties/backup/duty.md");
    s.run("todoer ls && todoer duty show backup");
    s.run("todoer duty done missing");
    s.run("git status --short --ignored && cat .todoer/duties/.gitignore");
    s.write(".todoer/duties/no-file/notes.txt", "Notes.\n");
    s.write(
        ".todoer/duties/bad-until/duty.md",
        "---\nuntil: 2026-02-30\n---\n# A typo\n",
    );
    s.run("TODOER_TODAY=2026-12-12 todoer ls");
    s.run("TODOER_TODAY=2026-12-13 todoer ls");
    s.run("TODOER_TODAY=2026-12-14 todoer duty show prod-errors");
    s.run("ls -A .todoer/duties");
    s.run("ls -R ../home/.todoer/trash && cat ../home/.todoer/trash/prod-errors/duty.md");
    s.run("TODOER_TODAY=2027-01-13 todoer ls && ls ../home/.todoer/trash");
    s.run("TODOER_TODAY=2027-01-14 todoer ls && ls ../home/.todoer/trash");
    s.run("todoer duty done bad-until");
    s.run("todoer duty rm no-file bad-until && todoer duty rm no-file");
    s.run("ls -A .todoer/duties && cat ../home/.todoer/trash/no-file/duty.md");
    s.run("TODOER_TODAY=2026-12-20 todoer trash");
    s.run("todoer trash nope");
    s.run("todoer trash clear now");
    s.run("todoer trash --help");
    s.run("todoer trash restore");
    s.run("todoer trash restore nope");
    s.run("todoer trash restore bad-until && head -4 .todoer/duties/bad-until/duty.md");
    s.run("todoer trash clear");
    s.run("todoer trash clear -c && ls -A ../home/.todoer/trash");
    s.run("todoer trash && todoer trash clear --confirm");
    s.assert_snapshot("duties");
}

#[test]
fn duties_in_home_outside_a_repository() {
    let mut s = Session::new("home-duties");
    s.run("cd .. && todoer duty add watch-prices --days 2 '# Watch the prices'");
    s.run("cd ../home && todoer ls && ls -A .todoer/duties");
    s.run("todoer ls");
    s.run("cd .. && TODOER_TODAY=2026-12-14 todoer ls");
    s.run(
        "TODOER_TODAY=2026-12-14 todoer duty add watch-prices --days 0 '# Watch the prices again'",
    );
    s.run(
        "TODOER_TODAY=2026-12-15 todoer ls && ls -A ../home/.todoer/duties ../home/.todoer/trash",
    );
    s.run("head -4 ../home/.todoer/trash/watch-prices-2/duty.md");
    s.run("cd .. && todoer trash");
    s.run("todoer duty add watch-prices --days 9 '# Another watch'");
    s.run("todoer trash restore watch-prices-2");
    s.run("todoer duty rm watch-prices && todoer trash restore watch-prices-3");
    s.run("cat .todoer/duties/watch-prices/duty.md");
    s.run("cd .. && TODOER_TODAY=2026-12-20 todoer trash restore home/.todoer/trash/watch-prices/");
    s.run("cat ../home/.todoer/duties/watch-prices/duty.md && ls -A ../home/.todoer/trash");
    s.write("../home/.todoer/trash/no-date/notes.txt", "Notes.\n");
    s.run("TODOER_TODAY=2027-01-14 todoer ls && ls -A ../home/.todoer/trash");
    s.assert_snapshot("duties_in_home_outside_a_repository");
}

const FAKE_AGENT: &str = r###"#!/bin/sh
file=.todoer/goals/$1.md
tick() {
  awk '/^## / { items = ($0 == "## Items") } items && !done && /^- \[ \]/ { sub(/- \[ \]/, "- [x]"); done = 1 } { print }' "$file" > "$file.new" && mv "$file.new" "$file"
}
set_status() {
  awk -v to="$1" '/^status:/ { if (to != "") print "status: " to; next } { print }' "$file" > "$file.new" && mv "$file.new" "$file"
}
run=$(($(cat "runs-$1" 2>/dev/null || echo 0) + 1))
echo "$run" > "runs-$1"
echo "agent run $run in $(basename "$PWD")"
step=$(sed -n "${run}p" "plan-$1")
case "$step" in
  tick) tick ;;
  fail) echo "You've hit your limit" >&2; exit 1 ;;
  done) tick; set_status done ;;
  blocked) set_status blocked ;;
  unknown) set_status finished ;;
  none) set_status "" ;;
esac
echo "step: ${step:-nothing}"
"###;

const GOAL_TEXT: &str = "---\ncommand: sh fake-agent.sh port\n---\n# Goal\nPort the parser to Rust.\n\n## Done when\n- [ ] cargo test passes\n\n## Items\n- [ ] Read the old parser\n- [ ] Write the new parser\n- [ ] Remove the old parser\n\n## Progress\n\n## Decisions\n\n## Blocked\n";

fn plan(s: &Session, goal: &str, steps: &[&str]) {
    s.write(&format!("plan-{goal}"), &format!("{}\n", steps.join("\n")));
    s.quiet(&format!("rm -f runs-{goal}"));
}

#[test]
fn goals() {
    let mut s = Session::new("goals");
    s.write("fake-agent.sh", FAKE_AGENT);
    s.write("goal.md", GOAL_TEXT);
    s.run("todoer goal add port < goal.md");
    s.note_file(".todoer/goals/port.md");
    s.run("todoer goal add port < goal.md");
    s.run("todoer goal add other '# Goal'");
    s.run("printf -- '---\\ncommand: x\\nstatus: finished\\n---\\n' | todoer goal add other");
    s.run("printf -- '---\\ncommand: x\\n---\\n# Goal\\nNo items.\\n' | todoer goal add other");
    s.run("todoer goal add Bad_Name < goal.md");
    s.run("todoer goal add");
    s.run("todoer goal nope");
    s.run("git status --short --ignored && cat .todoer/goals/.gitignore");
    s.run("todoer ls");
    s.run("todoer goal next port");
    plan(&s, "port", &["tick", "fail", "tick", "done"]);
    s.run("todoer goal exec port");
    s.run("todoer ls && todoer ls --json");
    s.run("todoer goal show port");
    s.run("todoer goal exec port");
    s.run("sed -e 's/^status: done/status: in-progress/' -e 's/- \\[x\\] Remove/- [ ] Remove/' .todoer/goals/port.md > p && mv p .todoer/goals/port.md");
    plan(&s, "port", &["blocked"]);
    s.run("todoer goal exec port --quiet");
    s.run("todoer goal exec port");
    s.run("sed 's/^status: blocked/status: in-progress/' .todoer/goals/port.md > p && mv p .todoer/goals/port.md");
    s.run("echo 'STATUS: DONE' >> .todoer/goals/port.md");
    plan(&s, "port", &["nothing", "fail", "nothing", "nothing"]);
    s.run("todoer goal exec port -q");
    plan(&s, "port", &["unknown"]);
    s.run("todoer goal exec port -q");
    s.run("todoer ls && todoer goal show port | head -3");
    s.run("sed 's/^status: finished/status: in-progress/' .todoer/goals/port.md > p && mv p .todoer/goals/port.md");
    plan(&s, "port", &["none"]);
    s.run("todoer goal exec port -q");
    s.run("todoer goal exec port");
    s.run("grep -c '^=== run' .todoer/goals/port.log && head -4 .todoer/goals/port.log");
    s.run("todoer goal rm port other; todoer goal rm port; ls -A .todoer/goals");
    s.assert_snapshot("goals");
}

#[test]
fn goals_in_home_outside_a_repository() {
    let mut s = Session::new("home-goals");
    s.write("../home/fake-agent.sh", FAKE_AGENT);
    s.write("../home/plan-port", "done\n");
    s.write("goal.md", GOAL_TEXT);
    s.run("cd .. && todoer goal add port < repo/goal.md");
    s.run("cd .. && todoer goal next port");
    s.run("cd .. && todoer goal exec port");
    s.run("cd ../home && ls -A .todoer/goals && todoer ls");
    s.assert_snapshot("goals_in_home_outside_a_repository");
}

fn setup_pr(s: &Session) -> std::path::PathBuf {
    s.write(
        "src/app.rs",
        "fn main() {\n    let a = 1;\n    let b = 2;\n    println!(\"{}\", a + b);\n}\n",
    );
    s.write("src/old.rs", "pub fn old() {}\n");
    s.write(
        "docs/guide.md",
        "# Guide\n\nline 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\n",
    );
    s.quiet("todoer add fix-the-sum 'Make the sum right.'");
    commit(s, "start");
    let work = worktree(s, "fix-sum");
    s.write(
        "../fix-sum/src/app.rs",
        "fn main() {\n    let a = 1;\n    let b = 3;\n    println!(\"{}\", a + b);\n}\n",
    );
    s.write("../fix-sum/docs/guide.md", "# Guide\n\nline 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\n");
    s.quiet("cd ../fix-sum && git mv src/old.rs src/lib.rs && todoer done fix-the-sum && git add -A && git commit -q -m 'Use three for b'");
    work
}

const PR: &str = ".todoer/prs/use-three-for-b";

#[test]
fn pull_requests() {
    let mut s = Session::new("prs");
    s.run("todoer pr ls");
    let work = setup_pr(&s);
    s.run("todoer pr submit");
    s.run("todoer pr submit --branch nope");
    s.run("todoer pr submit --branch main");
    s.run_in("todoer pr submit --branch main -n use-three-for-b", &work);
    s.run("todoer pr submit --branch fix-sum");
    s.run("todoer pr submit --branch fix-sum -n use-three-for-b -m 'b is three now.'");
    s.run("git log --format=%s -1 && git status --short && ls -a .todoer/prs/use-three-for-b");
    s.note_file(&format!("{PR}/pr.md"));
    commit(&s, "Submit use-three-for-b");
    s.run_in("todoer pr ls", &work);
    s.run("todoer pr ls");
    s.run("todoer pr ls --json");
    s.run("todoer ls && todoer ls --json");
    s.run("todoer pr show use-three-for-b --summary");
    s.run("todoer pr show .todoer/prs/use-three-for-b/");
    s.run("todoer pr show use-three-for-b docs/guide.md --context 2");
    s.run("todoer pr show use-three-for-b src/app.rs --context 1 --lines 3-3");
    s.run("todoer pr show use-three-for-b nope.rs");
    s.run("todoer pr show use-three-for-b src/app.rs --summary");
    let comments = [
        "src/app.rs:3 'Use a constant.'",
        "src/app.rs:2-4 'Format this.'",
        "src/app.rs:old:3 'Why two?'",
        "src/lib.rs 'Name it math.rs.'",
        "src/ 'Move under lib/.'",
        "'Add a test.'",
        "docs/guide.md:3 'Outside the changes.'",
        ".todoer/todos/fix-the-sum.md:old:1 'Is it done?'",
        ".todoer/todos/fix-the-sum.md:1 'Not in the new version.'",
        "src/app.rs:40 'x'",
        "src/nope.rs 'x'",
        "../x 'x'",
        "src/app.rs:1",
    ];
    for comment in comments {
        s.run(&format!("todoer pr comment use-three-for-b {comment}"));
    }
    s.run("echo 'From stdin.' | todoer pr comment use-three-for-b docs/guide.md:12");
    s.run("todoer pr show use-three-for-b --summary");
    s.run("todoer pr show use-three-for-b");
    s.run("git status --short");
    s.run("todoer show fix-the-sum");
    s.note_file(&format!("{PR}/review.md"));
    s.quiet(&format!(
        "git add {PR}/review.md && git commit -q -m 'Review use-three-for-b' -- {PR}/review.md"
    ));
    s.run("todoer pr ls");
    s.write("../fix-sum/src/app.rs", "fn main() {\n    let a = 1;\n    let b = B;\n    println!(\"{}\", a + b);\n}\n\nconst B: i32 = 3;\n");
    s.quiet("cd ../fix-sum && git commit -q -am 'Add a constant'");
    s.run("todoer pr submit --branch fix-sum -n use-three-for-b -m 'A constant.'");
    s.run("todoer pr submit --branch fix-sum -n use-three-for-b --update -m 'A constant.'");
    s.run("git status --short && ls .todoer/prs/use-three-for-b");
    s.note_file(&format!("{PR}/pr.md"));
    commit(&s, "Update use-three-for-b");
    s.run("todoer pr show use-three-for-b --summary");
    s.run("todoer pr comment use-three-for-b src/app.rs:7 'Why i32?'");
    s.run("todoer pr comment use-three-for-b docs/guide.md 'Say what the guide is for.'");
    s.run("todoer pr apply use-three-for-b --merge");
    commit(&s, "Review again");
    s.write("../fix-sum/docs/guide.md", "# Guide\n\nWhat the guide is for.\n\nline 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\nline 11\n");
    s.quiet("cd ../fix-sum && git commit -q -am 'Explain the guide'");
    s.run("todoer pr submit --branch fix-sum --update");
    s.run("todoer pr submit --branch fix-sum -n use-three-for-b --update");
    commit(&s, "Update use-three-for-b");
    s.run("todoer pr comment");
    s.run("todoer pr apply use-three-for-b --merge");
    s.run("git status --short && ls .todoer && cat src/app.rs");
    s.quiet("git commit -q -m 'todoer: merge use-three-for-b'");
    s.run("git log --format=%s -3 && git show --stat --format='%an <%ae>%n%B' HEAD");
    s.run("todoer pr ls && todoer ls");
    s.assert_snapshot("pull_requests");
}

#[test]
fn merging_and_closing() {
    let mut s = Session::new("merge");
    s.write("notes.txt", "notes\n");
    commit(&s, "notes");
    let work = setup_pr(&s);
    s.run("todoer pr submit --branch fix-sum -n 'First try'");
    s.run("todoer pr submit --branch fix-sum -n first-try");
    commit(&s, "Submit first-try");
    s.run("todoer pr close first-try");
    s.run("git status --short && ls .todoer");
    commit(&s, "Close first-try");
    s.quiet("echo more >> ../fix-sum/notes.txt");
    s.run("todoer pr submit --branch fix-sum -n second-try");
    s.quiet("cd ../fix-sum && git checkout -q -- notes.txt");
    s.run("todoer pr submit --branch fix-sum -n second-try");
    commit(&s, "Submit second-try");
    s.quiet("cd ../fix-sum && git switch -q -c fix-sum-2");
    s.run("todoer pr submit --branch fix-sum-2 -n second-try");
    s.run("todoer pr submit --branch fix-sum-2 -n nope --update");
    s.run("todoer pr submit --branch fix-sum-2 -n second-try --update -m 'From a new branch.'");
    commit(&s, "Update second-try");
    s.run_in("todoer pr ls", &work);
    s.run("todoer pr ls && git log --format=%s -1 && git status --short");
    s.quiet("git tag picked");
    s.quiet("echo more >> notes.txt");
    s.run("todoer pr apply second-try --merge");
    s.run("git log --format=%s -1 && git status --short && cat src/app.rs");
    s.quiet("git reset -q --hard picked && git clean -qfd src");
    s.write("src/app.rs", "fn main() {}\n");
    commit(&s, "change app on main");
    s.run("todoer pr apply second-try --merge");
    s.run("git log --format=%s -1 && git status --short");
    s.quiet("git reset -q --hard picked");
    s.run("todoer pr comment second-try 'Add a test.'");
    s.run("todoer pr apply second-try --merge");
    s.run("todoer pr apply second-try --merge --no-commit");
    s.run("todoer pr close second-try && git status --short && todoer pr ls");
    s.assert_snapshot("merging_and_closing");
}

#[test]
fn submitting_into_a_feature_branch() {
    let mut s = Session::new("into");
    let work = setup_pr(&s);
    s.quiet("git switch -q -c feature");
    s.run("todoer pr submit --branch fix-sum -n use-three-for-b");
    commit(&s, "Submit use-three-for-b");
    s.run("todoer pr ls && git switch -q main && todoer pr ls");
    s.quiet("echo more >> ../fix-sum/src/app.rs");
    s.run("git switch -q feature && todoer pr submit --branch fix-sum -n other");
    s.quiet("cd ../fix-sum && git checkout -q -- src/app.rs");
    s.run_in("todoer pr submit --branch feature -n other", &work);
    s.run("todoer pr apply use-three-for-b --merge");
    s.run("git status --short && todoer ls");
    s.quiet("git commit -q -m 'todoer: merge use-three-for-b'");
    s.quiet("todoer add follow-up && git add -A && git commit -q -m 'Plan follow-up'");
    s.quiet("git switch -q -c later && echo later > later.txt && git add -A && git commit -q -m later && git switch -q feature");
    s.run("todoer pr submit --branch later -n later");
    commit(&s, "Submit later");
    s.run("git switch -q main && todoer ls && todoer pr submit --branch feature -n feature");
    s.run("grep -E '^diff' .todoer/prs/feature/pr.patch");
    s.run("todoer ls && todoer pr show feature --summary");
    commit(&s, "Submit feature");
    s.run("todoer pr apply feature --merge");
    s.run("git status --short && todoer ls && todoer pr ls");
    s.assert_snapshot("submitting_into_a_feature_branch");
}

#[test]
fn applying_a_pull_request() {
    let mut s = Session::new("apply");
    setup_pr(&s);
    s.run("todoer pr submit --branch fix-sum -n use-three-for-b");
    commit(&s, "Submit use-three-for-b");
    s.quiet("git switch -q -c tweak");
    s.run("todoer pr apply nope");
    s.quiet("echo more >> docs/guide.md");
    s.run("todoer pr apply use-three-for-b");
    s.quiet("git checkout -q -- docs/guide.md");
    s.run("todoer pr apply use-three-for-b");
    s.run("git status --short && cat src/app.rs");
    s.run("todoer pr apply use-three-for-b");
    s.quiet("git commit -q -m 'Use three for b'");
    s.write(
        "src/app.rs",
        "fn main() {\n    let a = 1;\n    let b = 4;\n    println!(\"{}\", a + b);\n}\n",
    );
    s.quiet("git commit -q -am 'Use four for b' && git switch -q main");
    s.run("todoer pr submit --branch tweak --update -m 'Four.'");
    s.run("todoer pr submit --branch tweak -n use-three-for-b --update -m 'Four.'");
    s.run("git status --short && cat .todoer/prs/use-three-for-b/pr.md");
    s.run("grep -E '^(Subject|[-+] )' .todoer/prs/use-three-for-b/pr.patch");
    commit(&s, "Update use-three-for-b");
    s.write(
        "src/app.rs",
        "fn main() {\n    let a = 1;\n    let b = 5;\n    println!(\"{}\", a + b);\n}\n",
    );
    commit(&s, "Use five for b");
    s.run("todoer pr apply use-three-for-b --merge");
    s.quiet("git clone -q --depth 1 file://$PWD ../shallow");
    let shallow = s.path("shallow");
    s.run_in("todoer pr apply use-three-for-b --merge", &shallow);
    s.run_in(
        "git switch -q -c tweak && todoer pr apply use-three-for-b",
        &shallow,
    );
    s.quiet("git switch -q -c tweak-2");
    s.run("todoer pr apply use-three-for-b");
    s.run("git status --short && cat src/app.rs");
    s.write(
        "src/app.rs",
        "fn main() {\n    let a = 1;\n    let b = 4;\n    println!(\"{}\", a + b);\n}\n",
    );
    s.quiet("git add -A && git commit -q -m 'Resolve' && git switch -q main");
    s.run("todoer pr submit --branch tweak-2 -n use-three-for-b --update");
    s.run("git rev-parse HEAD && grep base .todoer/prs/use-three-for-b/pr.md");
    s.run("grep -E '^[-+] ' .todoer/prs/use-three-for-b/pr.patch");
    s.assert_snapshot("applying_a_pull_request");
}

#[test]
fn code_areas() {
    let mut s = Session::new("areas");
    s.write(
        ".todoer/areas",
        "# the last area that matches wins\nrust: *.rs\nlegacy: src/old.rs\napp: /src/app.rs /src/main.rs\nguides: guide.md\n",
    );
    commit(&s, "areas");
    setup_pr(&s);
    s.run("todoer pr submit --branch fix-sum -n use-three-for-b");
    let runs = [
        "todoer pr show use-three-for-b --summary",
        "todoer pr show use-three-for-b --summary -a legacy,app",
        "todoer pr show use-three-for-b --area app",
        "todoer pr show use-three-for-b -a legacy -a rust",
        "todoer pr show use-three-for-b --summary -x app",
        "todoer pr show use-three-for-b -x rust,legacy,app",
        "todoer pr show use-three-for-b -a app -x app",
        "todoer pr show use-three-for-b --summary -a nope",
    ];
    for command in runs {
        s.run(command);
    }
    s.assert_snapshot("code_areas");
}

#[test]
fn skill() {
    let mut s = Session::new("skill");
    s.run("todoer skill | head -5");
    s.run("mkdir -p src/app && cd src/app && todoer skill --init");
    s.run("todoer skill --init");
    s.run(
        "ls .claude/skills/todoer .agents/skills/todoer && head -3 .claude/skills/todoer/SKILL.md",
    );
    let notes = s.path("notes");
    std::fs::create_dir_all(&notes).unwrap();
    s.run_in("todoer skill --init", &notes);
    s.run_in("todoer skill --init", &notes);
    s.run("ls ~/.claude/skills/todoer ~/.agents/skills/todoer");
    s.assert_snapshot("skill");
}

#[test]
fn skill_refresh() {
    let mut s = Session::new("skill-refresh");
    s.run("todoer skill --init");
    s.run("cd ~ && todoer skill --init");
    s.run("git init -q ../empty");
    s.run("printf -- '---\\nname: todoer\\n---\\n%s\\nold\\n' \"$(grep 'Generated by' .claude/skills/todoer/SKILL.md)\" > .claude/skills/todoer/SKILL.md");
    s.run("echo 'my own skill' > .agents/skills/todoer/SKILL.md");
    s.run("sed -i 's/^# todoer$/# old/' ~/.claude/skills/todoer/SKILL.md");
    // in a repository with the skill: only that skill
    s.run("mkdir -p src && cd src && todoer skill --refresh");
    s.run("head -3 .agents/skills/todoer/SKILL.md; grep -c '^# todoer$' .claude/skills/todoer/SKILL.md ~/.claude/skills/todoer/SKILL.md");
    // in a repository without the skill: the skill in the home folder
    s.run("cd ../empty && todoer skill --refresh");
    s.run("todoer skill --refresh");
    s.assert_snapshot("skill_refresh");
}

#[cfg(unix)]
#[test]
fn closed_stdout_pipe_stops_quietly() {
    use std::os::unix::process::ExitStatusExt;
    let (reader, writer) = std::io::pipe().expect("make pipe");
    drop(reader);
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_todoer"))
        .arg("version")
        .stdout(writer)
        .output()
        .expect("run todoer");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(output.status.signal(), Some(13));
}

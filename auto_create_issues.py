#!/usr/bin/env python3
"""
Create the jot MVP backlog as GitHub issues.

What it does:
  1. Creates one issue per story (JOT-1 .. JOT-35) using the issue template layout.
  2. Adds labels for each story's epic and sprint (created if missing).
  3. Rewrites each "Blocked by" line with real issue numbers and adds native
     GitHub "blocked by" relationships.
  4. Optionally adds every issue to a GitHub Project and sets its Points field.

It is safe to re-run: progress is saved to a state file, and finished steps are skipped.

Requirements:
  - GitHub CLI (gh), recent enough to support `gh issue edit --add-blocked-by`
    (run `gh --version`; upgrade with `brew upgrade gh` if needed)
  - Logged in: `gh auth login`
  - For project support, the project scope: `gh auth refresh -s project`

Usage:
  # Preview everything without touching GitHub
  python3 create_jot_issues.py --repo you/jot --dry-run

  # Create issues only
  python3 create_jot_issues.py --repo you/jot

  # Create issues and add them to project #1 owned by you, setting "Points"
  python3 create_jot_issues.py --repo you/jot --project-owner you --project-number 1
"""

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path

# ---------------------------------------------------------------------------
# Backlog data
# ---------------------------------------------------------------------------

EPICS = {
    "E1": "Project foundation",
    "E2": "Storage layer",
    "E3": "Error capture",
    "E4": "Fingerprinting and matching",
    "E5": "Saving solutions",
    "E6": "Recall, browse, and search",
    "E7": "Release and distribution",
}

SPRINTS = {
    1: [1, 2, 3, 4, 5, 6, 7, 8],
    2: [10, 11, 12, 13, 16, 18, 19, 24, 27],
    3: [9, 17, 20, 23, 26, 28, 29, 30],
    4: [14, 15, 21, 22, 25, 31, 32, 33, 34, 35],
}

STORIES = [
    # --- E1: Project foundation ------------------------------------------
    dict(id=1, epic="E1", points=2, deps=[],
         title="Create the Cargo workspace",
         story="As a developer, I want a workspace with separate `core` and `cli` crates so that the journal logic can be reused by future apps.",
         criteria=[
             "Workspace contains `core` (library) and `cli` (binary named `jot`).",
             "`cli` depends on `core`; `core` has no dependency on `cli` or `clap`.",
             "`cargo fmt` and `cargo clippy -- -D warnings` pass on an empty project.",
             "`.gitignore`, license, and a stub README are committed.",
         ]),
    dict(id=2, epic="E1", points=2, deps=[1],
         title="CLI skeleton with subcommands",
         story="As a user, I want `jot --help` to list every command so that I can see what the tool does.",
         criteria=[
             "`clap` defines `run`, `recall`, `save`, `show`, `search`, `list`, `edit`, and `rm`, each printing \"not implemented\" for now.",
             "`jot --version` prints the crate version.",
             "Unknown commands exit with code 2 and a helpful message.",
         ]),
    dict(id=3, epic="E1", points=2, deps=[1],
         title="CI on macOS and Linux",
         story="As a developer, I want every push tested on macOS and Linux so that platform-specific breakage shows up the same day.",
         criteria=[
             "GitHub Actions runs build, test, fmt check, and clippy on `ubuntu-latest` and `macos-latest`.",
             "CI fails on any clippy warning.",
             "Cargo build cache is enabled so runs stay fast.",
         ]),
    dict(id=4, epic="E1", points=1, deps=[1],
         title="Data directory and configuration",
         story="As a user, I want jot to store its data in the standard place for my OS so that it doesn't clutter my home folder.",
         criteria=[
             "Uses the `directories` crate: XDG data dir on Linux, Application Support on macOS.",
             "`JOT_HOME` environment variable overrides the location (used by tests).",
             "The directory is created on first use.",
         ]),
    dict(id=5, epic="E1", points=2, deps=[1],
         title="Core error type and public API outline",
         story="As a developer, I want a defined API surface for `core` so that the CLI and future apps call the same functions.",
         criteria=[
             "`JotError` enum (via `thiserror`) covers storage, git, I/O, and not-found errors.",
             "A `Journal` struct exposes stubbed methods: `record_failure`, `find_matches`, `save_solution`, `get_problem`, `search`, `list`, `delete`.",
             "`core` contains no `println!`, `std::process::exit`, or stdin reads (checked by a grep in CI).",
         ]),

    # --- E2: Storage layer -----------------------------------------------
    dict(id=6, epic="E2", points=2, deps=[4, 5],
         title="SQLite connection setup",
         story="As a developer, I want a single place that opens the database correctly so that every command gets the same settings.",
         criteria=[
             "Uses `rusqlite` with the `bundled` feature (no system SQLite needed).",
             "Enables WAL mode and foreign keys on every connection.",
             "Opens `jot.db` in the data directory, or an in-memory database for tests.",
         ]),
    dict(id=7, epic="E2", points=3, deps=[6],
         title="Schema and migrations",
         story="As a developer, I want versioned migrations so that I can change the schema later without losing anyone's notes.",
         criteria=[
             "Migration runner uses SQLite's `user_version` and applies pending migrations in a transaction.",
             "Migration 1 creates `problems`, `solutions`, and `occurrences` as designed (including `raw_error`, `fingerprint`, `fp_version`).",
             "Indexes exist on `problems.fingerprint` and `solutions.problem_id`.",
             "Test: migrating a fresh database twice is a no-op.",
         ]),
    dict(id=8, epic="E2", points=3, deps=[7],
         title="Repository functions for problems and solutions",
         story="As a developer, I want typed insert, get, list, and delete functions so that the rest of `core` never writes raw SQL.",
         criteria=[
             "Rust structs `Problem`, `Solution`, and `Occurrence` map to the tables.",
             "Create, read, list (newest first, with limit), and delete for each; deleting a problem deletes its solutions and occurrences.",
             "Unit tests run against an in-memory database.",
         ]),
    dict(id=9, epic="E2", points=3, deps=[8],
         title="Full-text search index",
         story="As a user, I want my notes indexed for text search so that search and fuzzy matching are fast.",
         criteria=[
             "An FTS5 virtual table indexes problem `title` and `raw_error` plus solution `summary` and `body`.",
             "Triggers keep the index in sync on insert, update, and delete.",
             "Test: a saved note is findable by a word from its body immediately after saving.",
         ]),

    # --- E3: Error capture -----------------------------------------------
    dict(id=10, epic="E3", points=3, deps=[2],
         title="Run a wrapped command",
         story="As a user, I want `jot run -- <cmd>` to behave exactly like running `<cmd>` so that I can use it on every build without thinking.",
         criteria=[
             "Spawns the command with its arguments; stdout and stderr stream to the terminal live.",
             "jot exits with the same exit code as the command.",
             "Ctrl-C reaches the child process, and jot exits cleanly afterward.",
             "A missing command prints a clear error and exits 127.",
         ]),
    dict(id=11, epic="E3", points=3, deps=[10],
         title="Capture output while streaming",
         story="As a developer, I want output copied into a buffer as it streams so that jot can analyze a failure without delaying the user.",
         criteria=[
             "stdout and stderr are teed into a bounded buffer (last 2,000 lines or 256 KB, whichever is smaller).",
             "ANSI color codes are stripped from the captured copy but not from what the user sees.",
             "Test: a command printing 100,000 lines doesn't grow memory beyond the bound.",
         ]),
    dict(id=12, epic="E3", points=2, deps=[11, 13],
         title="Persist the last failure",
         story="As a user, I want the most recent failure saved so that `jot recall` and `jot save` know what I'm talking about.",
         criteria=[
             "On a non-zero exit, `core.record_failure` stores the command, working directory, exit code, captured output, timestamp, and git context.",
             "Only the latest failure is kept as \"last failure\"; a successful run does not clear it.",
             "`jot recall` and `jot save` report a clear message when no failure has been captured yet.",
         ]),
    dict(id=13, epic="E3", points=2, deps=[5],
         title="Collect git context",
         story="As a user, I want the repo, branch, and commit recorded automatically so that I never have to type them.",
         criteria=[
             "Shells out to `git` for repo root, remote URL, current branch, and HEAD SHA.",
             "Outside a repo, or without git installed, every field is empty and nothing fails.",
             "A detached HEAD records the SHA with no branch.",
         ]),
    dict(id=14, epic="E3", points=1, deps=[12],
         title="Recall from stdin or a file",
         story="As a user, I want `cmd 2>&1 | jot recall` and `jot recall --file build.log` so that I can check errors from CI logs or other sources.",
         criteria=[
             "Piped input is used instead of the last failure when stdin is not a terminal.",
             "`--file` reads the given path; a missing file gives a clear error.",
         ]),
    dict(id=15, epic="E3", points=2, deps=[11],
         title="Spike: terminal and interactive behavior",
         story="As a developer, I want to know how wrapping affects colors and interactive programs so that I can document limits instead of discovering them later.",
         criteria=[
             "Test with `cargo`, `npm`, `pytest`, and one interactive prompt; record whether colors and input still work.",
             "Write findings in `docs/capture-limitations.md`, including whether a pseudo-terminal is needed after the MVP.",
         ]),

    # --- E4: Fingerprinting and matching ---------------------------------
    dict(id=16, epic="E4", points=5, deps=[5],
         title="Normalizer v1",
         story="As a user, I want two versions of the same error to look identical to jot so that a fix is found even when paths or names differ.",
         criteria=[
             "Replaces file paths, `line:col` positions, hex addresses, UUIDs, timestamps, and standalone numbers with placeholders.",
             "Replaces quoted or backticked identifiers with a placeholder (so `notes` and `items` match).",
             "Lowercases and collapses whitespace.",
             "Table-driven tests: at least 20 input/expected pairs, including the `E0502` borrow-error example.",
         ]),
    dict(id=17, epic="E4", points=3, deps=[16],
         title="Key-line extraction",
         story="As a user, I want jot to focus on the lines that actually describe the error so that progress output and warnings don't hide a match.",
         criteria=[
             "Selects lines containing error markers (`error`, `panic`, `exception`, `fatal`, `failed`, `Traceback`, and similar) plus a small amount of context.",
             "Drops progress bars, download lines, and warnings.",
             "Caps the result at 10 lines; falls back to the last 10 lines when no marker is found.",
         ]),
    dict(id=18, epic="E4", points=2, deps=[16, 8],
         title="Fingerprint and reindex",
         story="As a developer, I want fingerprints tagged with an algorithm version so that improving the normalizer doesn't strand old notes.",
         criteria=[
             "Fingerprint = SHA-256 of the normalized key lines; stored with `fp_version`.",
             "`jot reindex` recomputes every fingerprint from `raw_error` with the current algorithm.",
             "On startup, jot warns if any rows have an older `fp_version`.",
         ]),
    dict(id=19, epic="E4", points=2, deps=[18],
         title="Matcher tier 1: exact fingerprint",
         story="As a user, I want an identical fingerprint to count as a confident match so that repeats are found instantly.",
         criteria=[
             "`core.find_matches` returns problems with the same fingerprint at confidence 100.",
             "Lookup uses the fingerprint index and completes in under 10 ms with 10,000 problems.",
         ]),
    dict(id=20, epic="E4", points=3, deps=[9, 19],
         title="Matcher tier 2: fuzzy search",
         story="As a user, I want close-but-not-identical errors suggested with a confidence score so that near misses still help.",
         criteria=[
             "When tier 1 finds nothing, query FTS5 (BM25) with the normalized tokens.",
             "Scores are mapped to a 0 to 100 confidence; results below a configurable threshold (default 50) are dropped.",
             "Returns at most 3 results, best first.",
         ]),
    dict(id=21, epic="E4", points=2, deps=[20],
         title="Ranking boosts",
         story="As a user, I want fixes from the same repo and tool ranked higher so that the most relevant fix comes first when several match.",
         criteria=[
             "Boosts for same repo, same tool (first word of the command), higher occurrence count, and recency.",
             "Boost weights live in one place and are covered by a test.",
         ]),
    dict(id=22, epic="E4", points=3, deps=[19],
         title="Error test corpus and accuracy check",
         story="As a developer, I want a corpus of real errors so that I can measure whether changes to matching help or hurt.",
         criteria=[
             "At least 30 real error pairs (\"same problem, different text\") from `cargo`, `npm`, `xcodebuild`, `python`, and `docker`, plus 10 negative pairs that must not match.",
             "A test reports match accuracy and false-positive rate.",
             "Accuracy of at least 80% with zero false positives above the threshold is the MVP bar.",
         ]),

    # --- E5: Saving solutions --------------------------------------------
    dict(id=23, epic="E5", points=5, deps=[12, 18],
         title="Save with the editor",
         story="As a user, I want `jot save` to open my editor with everything prefilled so that I only write what fixed it.",
         criteria=[
             "Opens `$VISUAL` or `$EDITOR` (falling back to `vi`, or `notepad` on Windows) on a template file.",
             "The template has a title line, a summary line, an optional body, and the error plus git context as comment lines for reference.",
             "Saving an empty summary aborts with \"nothing saved\".",
             "Creates the problem (with fingerprint) and the solution in one transaction, then prints the new ID and title.",
         ]),
    dict(id=24, epic="E5", points=1, deps=[12, 18],
         title="Quick save",
         story="As a user, I want `jot save -m \"restart docker\"` so that I can record a fix without leaving the terminal.",
         criteria=[
             "`-m` sets the summary; the title defaults to the first key error line, trimmed to 80 characters.",
             "`-t` optionally sets the title.",
         ]),
    dict(id=25, epic="E5", points=3, deps=[19, 23],
         title="Add a solution to an existing problem",
         story="As a user, I want a new fix for a known error attached to the existing problem so that I don't build up duplicates.",
         criteria=[
             "If the last failure matches an existing problem (tier 1), `jot save` adds a solution to it and says so.",
             "`--new` forces a separate problem.",
             "`jot show` lists every solution for a problem, newest first.",
         ]),
    dict(id=26, epic="E5", points=1, deps=[12, 19],
         title="Record occurrences",
         story="As a user, I want jot to count how often I hit a known problem so that frequent issues stand out.",
         criteria=[
             "Each captured failure that matches an existing problem adds an `occurrences` row with command, directory, repo, and time.",
             "`jot show` displays the count and the date last seen.",
         ]),

    # --- E6: Recall, browse, and search ----------------------------------
    dict(id=27, epic="E6", points=2, deps=[19, 12],
         title="`jot recall` output",
         story="As a user, I want `jot recall` to show my best past fixes for the current error so that I can act on them right away.",
         criteria=[
             "Shows up to 3 matches: ID, confidence, title, and solution summary.",
             "With no match, says so and suggests `jot save` once it's fixed.",
             "Exits 0 when a match is found and 1 when not, so scripts can use it.",
         ]),
    dict(id=28, epic="E6", points=2, deps=[27, 26],
         title="Passive recall in `jot run`",
         story="As a user, I want `jot run` to tell me automatically when I've seen a failure before so that I don't need to remember to check.",
         criteria=[
             "After a failure, prints one line to stderr: \"seen before (match N%) → #ID title\", or a short save hint when there's no match.",
             "The check adds under 100 ms after the command exits.",
             "`--quiet` and a config setting turn the hint off.",
             "Output never mixes into the command's stdout.",
         ]),
    dict(id=29, epic="E6", points=2, deps=[25],
         title="`jot show <id>`",
         story="As a user, I want to see a problem and all its fixes in one place so that I get the full context.",
         criteria=[
             "Shows title, the key error lines, each solution (summary, body, repo, branch, commit), and occurrence count.",
             "Output is readable plain text; `--raw` prints the full original error.",
         ]),
    dict(id=30, epic="E6", points=2, deps=[9],
         title="`jot search <text>`",
         story="As a user, I want to search my notes by any words so that I can find a fix when I don't have the error in front of me.",
         criteria=[
             "Full-text search over titles, errors, summaries, and bodies, ranked by relevance.",
             "Shows ID, title, and a short snippet with the match.",
         ]),
    dict(id=31, epic="E6", points=3, deps=[23],
         title="`jot list`, `jot edit`, and `jot rm`",
         story="As a user, I want to browse, correct, and delete entries so that my journal stays accurate.",
         criteria=[
             "`list` shows recent problems (default 20, `--limit` to change) with solution counts.",
             "`edit <id>` reopens the solution in the editor template and saves changes.",
             "`rm <id>` asks for confirmation (skipped with `--yes`) and removes the problem and its solutions.",
         ]),
    dict(id=32, epic="E6", points=2, deps=[27, 29],
         title="JSON output",
         story="As a developer, I want `--json` on `recall`, `show`, `search`, and `list` so that editor plugins and scripts can use jot before the library bindings exist.",
         criteria=[
             "Output is valid JSON with a documented, stable shape.",
             "A test checks each command's JSON against a snapshot.",
         ]),

    # --- E7: Release and distribution ------------------------------------
    dict(id=33, epic="E7", points=3, deps=[3],
         title="Static release builds",
         story="As a user, I want a prebuilt binary for my platform so that I don't need Rust installed.",
         criteria=[
             "A tagged release triggers GitHub Actions to build macOS arm64 and x86_64, plus Linux x86_64 and arm64 (musl, fully static).",
             "Artifacts are uploaded to the GitHub release with SHA-256 checksums.",
             "A smoke test runs `jot --version` on each built binary.",
         ]),
    dict(id=34, epic="E7", points=2, deps=[33],
         title="Install script and Homebrew tap",
         story="As a user, I want a one-line install so that trying jot takes seconds.",
         criteria=[
             "`install.sh` detects OS and architecture, downloads the right binary, verifies its checksum, and installs to `~/.local/bin`.",
             "A Homebrew tap formula installs jot on macOS and Linux.",
         ]),
    dict(id=35, epic="E7", points=1, deps=[28],
         title="README and quickstart",
         story="As a new user, I want a short guide so that I can get value from jot in five minutes.",
         criteria=[
             "README covers install, the run → save → recall loop with a real example, and where data is stored.",
             "Suggests shell aliases (for example `alias cb='jot run -- cargo build'`) so wrapping becomes a habit.",
             "Links to the capture limitations from JOT-15.",
         ]),
]

EPIC_COLORS = ["1d76db", "0e8a16", "fbca04", "d93f0b", "5319e7", "006b75", "b60205"]
SPRINT_COLOR = "c5def5"

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

SPRINT_OF = {sid: n for n, ids in SPRINTS.items() for sid in ids}
BY_ID = {s["id"]: s for s in STORIES}


def validate():
    """Catch mistakes in the backlog data before anything is created."""
    ids = set(BY_ID)
    assert len(ids) == len(STORIES), "duplicate story IDs"
    for s in STORIES:
        assert s["epic"] in EPICS, f"JOT-{s['id']}: unknown epic {s['epic']}"
        assert s["id"] in SPRINT_OF, f"JOT-{s['id']}: not assigned to a sprint"
        for d in s["deps"]:
            assert d in ids, f"JOT-{s['id']}: depends on unknown JOT-{d}"
    assert set(SPRINT_OF) == ids, "sprint plan lists stories that don't exist"


def epic_label(code):
    # GitHub label names can't contain commas (gh also splits --label on commas)
    return f"epic: {code} {EPICS[code].replace(',', '')}"


def sprint_label(n):
    return f"sprint {n}"


def issue_title(s):
    return f"JOT-{s['id']}: {s['title']}"


def issue_body(s, numbers):
    """Build the body in the same layout as .github/issue_template.md."""
    refs = [f"#{numbers[d]}" if d in numbers else f"JOT-{d}" for d in s["deps"]]
    blocked = ", ".join(refs) if refs else "none"
    criteria = "\n".join(f"- [ ] {c}" for c in s["criteria"])
    return (
        f"**Points:** {s['points']}\n"
        f"**Blocked by:** {blocked}\n"
        f"**Epic:** JOT-{s['epic']} · {EPICS[s['epic']]}\n"
        f"\n"
        f"## User story\n"
        f"{s['story']}\n"
        f"\n"
        f"## Acceptance criteria\n"
        f"{criteria}\n"
        f"\n"
        f"## Notes\n"
        f"Backlog ID: JOT-{s['id']} · Sprint {SPRINT_OF[s['id']]}\n"
    )


class GH:
    def __init__(self, dry_run):
        self.dry_run = dry_run

    def run(self, *args, mutating=True):
        cmd = ["gh", *map(str, args)]
        if self.dry_run and mutating:
            shown = " ".join(a if len(a) < 60 else a[:57] + "..." for a in cmd)
            print(f"    [dry-run] {shown}")
            return ""
        result = subprocess.run(cmd, capture_output=True, text=True)
        if result.returncode != 0:
            raise RuntimeError(f"{' '.join(cmd[:4])} ... failed:\n{result.stderr.strip()}")
        return result.stdout.strip()


def load_state(path):
    if path.exists():
        return json.loads(path.read_text())
    return {}


def save_state(path, state, dry_run):
    if not dry_run:
        path.write_text(json.dumps(state, indent=2))


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------

def main():
    p = argparse.ArgumentParser(description="Create the jot MVP backlog as GitHub issues.")
    p.add_argument("--repo", required=True, help="owner/name of the repository, e.g. you/jot")
    p.add_argument("--project-owner", help="user or org that owns the project (use @me for yourself)")
    p.add_argument("--project-number", type=int, help="project number from its URL")
    p.add_argument("--points-field", default="Points", help="name of the project's Number field for points")
    p.add_argument("--state", default=".jot_issues_state.json", help="file that records progress")
    p.add_argument("--no-labels", action="store_true", help="skip epic and sprint labels")
    p.add_argument("--dry-run", action="store_true", help="print what would happen without changing GitHub")
    args = p.parse_args()

    validate()
    use_project = args.project_number is not None
    if use_project and not args.project_owner:
        p.error("--project-owner is required with --project-number")

    if not args.dry_run:
        if not shutil.which("gh"):
            sys.exit("GitHub CLI (gh) not found. Install it from https://cli.github.com")
        try:
            GH(False).run("auth", "status", mutating=False)
        except RuntimeError:
            sys.exit("Not logged in. Run: gh auth login")

    gh = GH(args.dry_run)
    state_path = Path(args.state)
    state = load_state(state_path)
    total_points = sum(s["points"] for s in STORIES)
    print(f"{len(STORIES)} stories, {total_points} points → {args.repo}"
          + (" (dry run)" if args.dry_run else ""))

    # --- Labels ---------------------------------------------------------
    if not args.no_labels:
        print("\nLabels")
        for i, code in enumerate(EPICS):
            gh.run("label", "create", epic_label(code), "--repo", args.repo,
                   "--color", EPIC_COLORS[i % len(EPIC_COLORS)],
                   "--description", f"jot epic JOT-{code}", "--force")
        for n in SPRINTS:
            gh.run("label", "create", sprint_label(n), "--repo", args.repo,
                   "--color", SPRINT_COLOR, "--description", f"jot MVP sprint {n}", "--force")
        print("  epic and sprint labels ready")

    # --- Pass 1: create issues -------------------------------------------
    print("\nCreating issues")
    fake_number = 1000  # placeholder numbers so the dry run can show pass 2
    for s in STORIES:
        key = str(s["id"])
        if key in state:
            print(f"  JOT-{s['id']}: already #{state[key]['number']}, skipping")
            continue
        numbers = {int(k): v["number"] for k, v in state.items()}
        cmd = ["issue", "create", "--repo", args.repo,
               "--title", issue_title(s), "--body", issue_body(s, numbers)]
        if not args.no_labels:
            cmd += ["--label", epic_label(s["epic"]), "--label", sprint_label(SPRINT_OF[s["id"]])]
        url = gh.run(*cmd)
        if args.dry_run:
            fake_number += 1
            number, url = fake_number, f"https://github.com/{args.repo}/issues/{fake_number}"
        else:
            url = url.splitlines()[-1].strip()
            number = int(url.rstrip("/").split("/")[-1])
        state[key] = {"number": number, "url": url}
        save_state(state_path, state, args.dry_run)
        print(f"  JOT-{s['id']} → #{number}  {s['title']}")

    numbers = {int(k): v["number"] for k, v in state.items()}

    # --- Pass 2: real issue numbers and blocked-by links -------------------
    print("\nLinking dependencies")
    warned = False
    for s in STORIES:
        entry = state[str(s["id"])]
        if entry.get("deps_done") or not s["deps"]:
            continue
        num = entry["number"]
        gh.run("issue", "edit", num, "--repo", args.repo, "--body", issue_body(s, numbers))
        blockers = ",".join(str(numbers[d]) for d in s["deps"])
        try:
            gh.run("issue", "edit", num, "--repo", args.repo, "--add-blocked-by", blockers)
        except RuntimeError as e:
            if not warned:
                print("  ! Could not add native blocked-by links. Your gh may be too old "
                      "(try `gh upgrade` or `brew upgrade gh`), then re-run this script.\n"
                      f"    Details: {e}")
                warned = True
            continue  # leave deps_done unset so a re-run retries
        entry["deps_done"] = True
        save_state(state_path, state, args.dry_run)
        print(f"  #{num} blocked by {', '.join('#' + b for b in blockers.split(','))}")

    # --- Pass 3: project and Points field ----------------------------------
    if use_project:
        print("\nAdding to project")
        project_id = field_id = None
        if not args.dry_run:
            proj = json.loads(gh.run("project", "view", args.project_number,
                                     "--owner", args.project_owner, "--format", "json",
                                     mutating=False))
            project_id = proj["id"]
            fields = json.loads(gh.run("project", "field-list", args.project_number,
                                       "--owner", args.project_owner, "--format", "json",
                                       mutating=False))["fields"]
            field_id = next((f["id"] for f in fields if f["name"] == args.points_field), None)
            if not field_id:
                print(f"  ! No field named '{args.points_field}'. Add a Number field with that "
                      "name in the project settings, then re-run to fill in points.")

        for s in STORIES:
            entry = state[str(s["id"])]
            if "item_id" not in entry:
                out = gh.run("project", "item-add", args.project_number,
                             "--owner", args.project_owner, "--url", entry["url"],
                             "--format", "json")
                entry["item_id"] = json.loads(out)["id"] if out else "dry-run"
                save_state(state_path, state, args.dry_run)
            if (field_id or args.dry_run) and not entry.get("points_done"):
                gh.run("project", "item-edit", "--id", entry["item_id"],
                       "--project-id", project_id or "PROJECT_ID",
                       "--field-id", field_id or "FIELD_ID",
                       "--number", s["points"])
                entry["points_done"] = True
                save_state(state_path, state, args.dry_run)
            print(f"  #{entry['number']} in project, {s['points']} pts")

    print("\nDone." + ("" if args.dry_run else f" Progress saved in {state_path}."))


if __name__ == "__main__":
    main()
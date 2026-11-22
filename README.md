# jot

**A solution journal for engineers.** jot remembers how you fixed an error so you don't have to.

You've hit an error, known you solved it before, and had no idea how. jot fixes that. Run your commands through `jot run`, and it captures failures as they happen. Save the fix once, and the next time a similar error shows up, jot finds the fix and shows it to you.

```
$ jot run -- cargo build
error[E0502]: cannot borrow `notes` as mutable because it is also borrowed as immutable
jot: no previous fix found. After fixing it, run `jot save`.
```

> **Status:** early development. The workspace, storage layer, and error capture (epics E1–E3) are the current focus. Matching, saving, and recall are described under [Roadmap](#roadmap).

---

## Table of contents

- [Install](#install)
- [Quick start](#quick-start)
- [Commands](#commands)
- [Configuration](#configuration)
- [Architecture](#architecture)
- [Data model](#data-model)
- [How error capture works](#how-error-capture-works)
- [Development](#development)
- [Roadmap](#roadmap)
- [License](#license)

---

## Install

### Build from source

Prebuilt binaries aren't available yet, so for now you build jot from source.

**Requirements**

- Rust (stable), installed with [rustup](https://rustup.rs)
- `git`, used to collect repository context. jot still works without it.

No system SQLite is needed. jot compiles SQLite into the binary.

```bash
git clone https://github.com/BradleyCurci/jot.git
cd jot
cargo install --path cli
```

This installs the `jot` binary to `~/.cargo/bin`. Make sure that directory is on your `PATH`, then check the install:

```bash
jot --version
```

### Supported platforms

| Platform | Status |
| --- | --- |
| macOS (Apple Silicon, Intel) | Supported, tested in CI |
| Linux (x86_64, arm64) | Supported, tested in CI |
| Windows | Not yet supported |

---

## Quick start

**1. Wrap the commands you run often.** `jot run` behaves exactly like the command it wraps: same output, same colors, same exit code.

```bash
jot run -- cargo build
jot run -- npm test
```

**2. When a command fails, jot keeps a copy of the failure.** You'll see the error as usual, and jot stores it as the *last failure*.

**3. Check an error from somewhere else** by piping it in or pointing jot at a log file:

```bash
cargo build 2>&1 | jot recall
jot recall --file ci-build.log
```

**Tip:** shell aliases make wrapping a habit.

```bash
alias cb='jot run -- cargo build'
alias ct='jot run -- cargo test'
```

---

## Commands

| Command | Description | Status |
| --- | --- | --- |
| `jot run -- <cmd> [args...]` | Run a command and capture its output if it fails | Available |
| `jot recall [--file <path>]` | Look up past fixes for the last failure, piped input, or a log file | Input handling available; matching in progress |
| `jot save` | Record how you fixed the last failure | Planned |
| `jot show <id>` | Show a problem and all its fixes | Planned |
| `jot search <text>` | Full-text search across your journal | Planned |
| `jot list` / `jot edit <id>` / `jot rm <id>` | Browse, edit, and delete entries | Planned |
| `jot --help` / `jot --version` | Help and version info | Available |

### `jot run`

```bash
jot run -- <command> [args...]
```

Everything after `--` is passed to the command unchanged.

- Output streams to your terminal live. jot never buffers or delays what you see.
- jot exits with the **same exit code** as the command, so it's safe to use in scripts and CI.
- **Ctrl-C** goes to the command, and jot exits cleanly after it.
- If the command doesn't exist, jot prints a clear error and exits with code `127`.
- If the command fails (non-zero exit), jot saves the output, command, working directory, exit code, time, and git context as the **last failure**.

A successful run doesn't clear the last failure, so you can retry a few things before saving the fix.

### `jot recall`

```bash
jot recall                      # use the last failure captured by `jot run`
some-command 2>&1 | jot recall  # use piped input
jot recall --file build.log     # use a log file
```

When stdin is piped, jot uses it instead of the last failure. If nothing has been captured and no input is given, jot says so and suggests using `jot run`.

### Exit codes

| Code | Meaning |
| --- | --- |
| Same as the wrapped command | `jot run` passes the command's exit code through |
| `2` | Unknown command or invalid arguments |
| `127` | `jot run` couldn't find the command |

---

## Configuration

### Where jot stores data

jot keeps everything in one local SQLite database, `jot.db`, in your platform's standard data directory:

| Platform | Location |
| --- | --- |
| macOS | `~/Library/Application Support/jot/` |
| Linux | `$XDG_DATA_HOME/jot/` (usually `~/.local/share/jot/`) |

The directory is created the first time you use jot. Your data never leaves your machine.

### Environment variables

| Variable | Purpose |
| --- | --- |
| `JOT_HOME` | Use a different data directory. Handy for tests or keeping separate journals. |

```bash
JOT_HOME=/tmp/jot-test jot run -- cargo build
```

---

## Architecture

jot is a Cargo workspace with two crates. The split is deliberate: all journal logic lives in a library, so the same code can power the CLI now and a macOS app, VS Code extension, or team server later.

```
jot/
├── core/          # library: all journal logic
│   ├── api        # Journal struct: the public API
│   ├── storage    # SQLite connection, migrations, repositories, FTS index
│   ├── capture    # failure records and output buffering
│   ├── git        # repository context (repo, branch, commit)
│   └── error      # JotError
├── cli/           # binary `jot`: argument parsing and terminal output
└── docs/
    └── capture-limitations.md
```

```
            ┌──────────────────────────────┐
  terminal  │            cli               │   clap, process spawning,
  ────────► │  parse args · stream output  │   printing, exit codes
            └──────────────┬───────────────┘
                           │  Journal API
            ┌──────────────▼───────────────┐
            │            core              │
            │  ┌─────────┐   ┌──────────┐  │
            │  │ capture │   │   git    │  │
            │  └────┬────┘   └────┬─────┘  │
            │       └──────┬──────┘        │
            │        ┌─────▼─────┐         │
            │        │  storage  │         │
            │        └─────┬─────┘         │
            └──────────────┼───────────────┘
                           ▼
                    jot.db (SQLite, WAL)
```

### The core boundary

The most important rule in the codebase: **`core` never acts like a CLI.**

- No `println!` or other terminal output
- No reading from stdin
- No `std::process::exit`

`core` takes inputs and returns values or a `JotError`. The host (today the CLI, later an app or extension) decides how to present results. CI enforces this rule with a check that fails the build if any of those calls show up in `core`.

### Public API

The `Journal` struct is the single entry point into `core`:

| Method | Purpose |
| --- | --- |
| `record_failure` | Store a captured failure as the last failure |
| `find_matches` | Find saved problems similar to an error |
| `save_solution` | Record a fix for a problem |
| `get_problem` | Fetch a problem with its solutions and occurrences |
| `search` | Full-text search |
| `list` | List recent problems |
| `delete` | Remove a problem and everything attached to it |

The API is synchronous and coarse-grained, with simple inputs and outputs. That keeps it easy to expose to other languages later (Swift through UniFFI, TypeScript through napi-rs or WebAssembly).

### Errors

`JotError` (built with `thiserror`) covers four categories:

| Variant | When it happens |
| --- | --- |
| `Storage` | Database open, migration, or query failures |
| `Git` | Unexpected git failures (a missing repo or missing git is *not* an error) |
| `Io` | File and process I/O |
| `NotFound` | A requested problem, solution, or last failure doesn't exist |

### Key dependencies

| Crate | Used for |
| --- | --- |
| `clap` | CLI argument parsing (`cli` only) |
| `rusqlite` (`bundled`) | SQLite, compiled into the binary |
| `directories` | Platform data directories |
| `thiserror` | The `JotError` type |

---

## Data model

The SQLite database is the contract between jot and every future app that reads it, so the schema is versioned and documented here.

The central design choice is that **problems and solutions are separate**. One error can have several causes ("connection refused" might be Docker in one repo and a wrong port in another), so one problem can have many solutions.

```
problems 1 ──< solutions
         1 ──< occurrences
```

### `problems`

A distinct error, identified by its normalized fingerprint.

| Column | Type | Notes |
| --- | --- | --- |
| `id` | INTEGER | Primary key |
| `title` | TEXT | Short human-readable name |
| `raw_error` | TEXT | Original error output, kept verbatim |
| `fingerprint` | TEXT | Normalized form used for matching (indexed) |
| `fp_version` | INTEGER | Version of the normalization algorithm that produced the fingerprint |
| `tool` | TEXT | e.g. `cargo`, `npm`, `xcodebuild` |
| `created_at` | TEXT | ISO 8601 timestamp |

`raw_error` is always kept so that every fingerprint can be regenerated when the normalizer improves. `fp_version` records which algorithm made each one.

### `solutions`

A fix for a problem.

| Column | Type | Notes |
| --- | --- | --- |
| `id` | INTEGER | Primary key |
| `problem_id` | INTEGER | References `problems.id` (indexed) |
| `summary` | TEXT | One line: what fixed it |
| `body` | TEXT | Optional markdown: why, steps, links |
| `repo` | TEXT | Remote URL or path |
| `branch` | TEXT | Branch at the time of the fix |
| `commit_sha` | TEXT | Commit at the time of the fix |
| `files_changed` | TEXT | JSON list of paths |
| `created_at` | TEXT | ISO 8601 timestamp |

### `occurrences`

Each time a known problem shows up again. Used to show how often you hit an error and to rank matches.

| Column | Type | Notes |
| --- | --- | --- |
| `id` | INTEGER | Primary key |
| `problem_id` | INTEGER | References `problems.id` |
| `command` | TEXT | The command that failed |
| `cwd` | TEXT | Working directory |
| `repo` | TEXT | Repository, if any |
| `seen_at` | TEXT | ISO 8601 timestamp |

### Full-text search

An FTS5 virtual table indexes problem `title` and `raw_error` plus solution `summary` and `body`. Triggers keep it in sync on every insert, update, and delete, so a note is searchable the moment it's saved.

### Connection settings and migrations

- Every connection enables **WAL mode**, so the CLI and a future desktop app can use the database at the same time, and **foreign keys**, so deleting a problem deletes its solutions and occurrences.
- Migrations are tracked with SQLite's `user_version` and applied in a transaction. Running migrations on an up-to-date database does nothing.
- Code outside `storage` never writes SQL. It goes through typed repository functions that work with `Problem`, `Solution`, and `Occurrence` structs.

---

## How error capture works

Shells record the commands you run but not their output, so by the time you notice an error, the text is gone. `jot run` solves this by sitting between you and the command.

```
command ──stdout/stderr──► jot ──► your terminal (unchanged, live)
                            │
                            └─► capture buffer (ANSI stripped, bounded)
                                     │
                          on non-zero exit
                                     ▼
                     last failure + git context ──► jot.db
```

### Output buffering

- stdout and stderr are copied into a buffer while they stream to your terminal.
- The buffer keeps the **last 2,000 lines or 256 KB**, whichever is smaller, so a command that prints millions of lines can't exhaust memory. Errors usually appear near the end of the output, which is the part that's kept.
- ANSI color codes are stripped from the stored copy, but not from what you see.

### Git context

When a failure is recorded, jot asks `git` for:

- the repository root and remote URL
- the current branch
- the HEAD commit SHA

If you're outside a repository, or git isn't installed, these fields are left empty and nothing fails. With a detached HEAD, jot records the commit SHA without a branch.

### Known limitations

Because jot sits between the command and the terminal, some programs may behave differently when wrapped, especially interactive ones that expect a real terminal. Some tools also turn off colors when their output isn't a terminal. See [`docs/capture-limitations.md`](docs/capture-limitations.md) for what's been tested with `cargo`, `npm`, `pytest`, and interactive prompts.

---

## Development

```bash
cargo build                    # build everything
cargo test                     # run all tests
cargo fmt --check              # formatting
cargo clippy -- -D warnings    # lints (warnings fail the build)
```

Tests run against an in-memory database, and `JOT_HOME` points tests at a temporary directory, so they never touch your real journal.

### Continuous integration

Every push runs build, tests, formatting, and clippy on both `ubuntu-latest` and `macos-latest` with GitHub Actions. CI also checks the core boundary rule. Testing on Linux from day one keeps macOS-only behavior from slipping in unnoticed.

### Contributing guidelines

- Keep logic in `core` and presentation in `cli`.
- Schema changes go in a new migration. Never edit an existing one.
- Add tests next to the code they cover, using the in-memory database.

---

## Roadmap

The MVP is tracked as seven epics. This README covers the first three.

| Epic | Scope | Status |
| --- | --- | --- |
| E1 · Project foundation | Workspace, CLI skeleton, CI, data directory, core API | In progress |
| E2 · Storage layer | SQLite, migrations, repositories, full-text index | In progress |
| E3 · Error capture | `jot run`, output capture, git context, piped input | In progress |
| E4 · Fingerprinting and matching | Normalizing errors and finding similar past problems | Planned |
| E5 · Saving solutions | `jot save` with editor and quick-save modes | Planned |
| E6 · Recall, browse, and search | Automatic recall in `jot run`, `show`, `search`, `list`, JSON output | Planned |
| E7 · Release and distribution | Static binaries, install script, Homebrew tap | Planned |

**After the MVP:** automatic capture through shell hooks, smarter matching, Windows support, a VS Code extension, a macOS app, and optional team sharing.

---

## License

See [LICENSE](LICENSE).
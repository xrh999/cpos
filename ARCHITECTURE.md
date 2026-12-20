# CPOS architecture

CPOS is three local clients plus a static website. Capture, execution, templates,
and submission communicate over `127.0.0.1`. The browser companion's Compete
feature additionally uses public ntfy.sh topics for race delivery and matching;
Codeforces public submissions act as the referee.

**Current releases:** terminal app 0.3.0 · VS Code extension 0.6.3 · browser companion 0.17.1 (Chrome + Firefox) (see [CHANGELOG.md](CHANGELOG.md)).

```
┌─────────────────┐     capture / submit      ┌──────────────────┐
│ Browser         │ ───────────────────────▶│ VS Code (:27122) │
│ companion       │                         │  extension       │
└────────┬────────┘                         └────────┬─────────┘
         │                                           │
         │ capture / submit                          │ forward capture
         ▼                                           ▼
┌─────────────────┐                         ┌──────────────────┐
│ Terminal TUI    │◀────── localhost ──────▶│ Shared data dirs │
│ (:27121)        │                         │ (config, cache)  │
└─────────────────┘                         └──────────────────┘
```

## Components

| Path | Role |
| --- | --- |
| `src/` | Terminal application (ratatui UI, sync, recommendations, local test runner) |
| `extensions/vscode/` | VS Code extension: side panel, webview UI, capture HTTP server |
| `extensions/chrome/` | Chrome/Edge/Brave browser companion: DOM capture, submit autofill, popup-toggleable practice/site tools, and Compete delivery/refereeing. Most features use public judge data + localhost; Compete also uses ntfy.sh |
| `extensions/firefox/` | Firefox browser companion: full feature parity with Chrome over the same localhost capture/submit protocol, source/self-installed until AMO publishing |
| `docs/` | Static landing site |

## Localhost protocol

Both CPOS applications expose a small HTTP API bound to the loopback interface.

| Port | Owner | Implementation |
| --- | --- | --- |
| `27121` | Terminal TUI | `src/engine/capture.rs` |
| `27122` | VS Code extension | `extensions/vscode/src/extension.ts` |

The browser companion polls **both** ports so captures and submissions work whether one or both apps are running.

| Method | Path | Purpose |
| --- | --- | --- |
| `POST` | `/capture/problem` | Problem metadata, sample tests, optional `solution_path` from VS Code |
| `POST` | `/capture/cses-progress` | CSES solved and attempted task identifiers |
| `GET` | `/pending-submit` | Browser polls for a queued submission |
| `POST` | `/pending-submit/consumed` | Clear the queue after autofill completes |
| `GET` | `/config` | Read the default language and shared per-language templates |
| `POST` | `/config` | Save a shared template or default language |
| `GET/POST` | `/challenges` | VS Code-only mirror for Compete races, public matches, identity, and matching preferences |
| `POST` | `/run` | VS Code-only: compile and run supplied code against caller-supplied samples (powers the in-browser editor's Run, with optional execution trace) |
| `GET` | `/recommend` | Central practice engine (terminal app only): mode/tags/rating/year query → scored, reasoned recommendations |
| `GET` | `/health` | Liveness check |

Cross-origin headers are permissive because traffic never leaves the machine.

## Capture flow

1. The user opens a Codeforces, CSES, or AtCoder problem in the browser (logged in when they plan to submit later).
2. A content script reads public sample input and output from the page DOM.
3. On Codeforces, when the statement uses grouped sample lines, the companion also records per-block line counts (`input_block_sizes`) for the VS Code panel.
4. The companion `POST`s JSON to `127.0.0.1:27122` and/or `27121`.
5. The receiving app stores samples and updates its problem metadata. It creates and opens a solution file only when automatic file creation is enabled (the default).
6. VS Code forwards captures to the TUI when both are running, including the on-disk `solution_path` when files are saved in the open workspace folder.

## Submit flow

CPOS does **not** post solutions to Codeforces, CSES, or AtCoder from the editor over HTTP. That approach conflicts with anti-bot protection and session handling. Instead, the editor queues submission data locally and the browser companion autofills the judge form in the user’s existing logged-in tab.

1. The user runs **Submit** in VS Code or presses `s` in the terminal.
2. The active app writes `{ code, language, submitUrl, contest, index, … }` and serves it at `GET /pending-submit`.
3. The browser companion opens or focuses the submit URL, waits for the form, and runs an injected script in the page **main world** (required for the source textarea and submit controls).
4. The script sets the hidden source field, program language, and problem identifier, then activates the submit control. It avoids `change` events on language or problem fields that would reset the Ace editor and clear the source.
5. On success, the app receives `POST /pending-submit/consumed`.

Passwords and session cookies remain in the browser; CPOS does not read or store judge credentials.

## Solution files and sync

| Location | Contents |
| --- | --- |
| User’s open folder (VS Code) | Solution sources (e.g. `1982C.cpp`) when `cpos.saveLocation` is `workspaceFolder` |
| `~/cpos/` or configured `workspace_dir` | Default terminal workspace (`codeforces/`, `cses/`, templates) |
| `~/.config/cpos/` (or `$XDG_CONFIG_HOME/cpos/`) | All shared user files on every platform: `config.toml`, per-language `templates/`, `cpos.db` SQLite cache, CSES progress, raw AtCoder bulk JSON (`atcoder/`), statements/tests, and VS Code sample cache, problem metadata, sessions, and compile artifacts (`samples/`, `problems/`, `build/`, `last-problem.json`) |

The TUI Config tab's **Auto Create Files** setting (serialized as `auto_create_files`, on by default) controls automatic solution-file creation in both the TUI and VS Code capture flow. When off, CPOS still captures problem metadata, statements, and samples, but does not create or open a source file. Existing source files are still opened normally.

When VS Code has forwarded a `solution_path`, or the terminal detects a recent session or project-like working directory, pressing **`o`** in the TUI uses that folder instead of only `~/cpos/`.

Shared templates are stored per language in the CPOS config directory. The TUI
and VS Code runner expose them over `/config`; browser edits are cached locally
when offline and pushed when either runner reconnects. Legacy VS Code
`cpos.templateFile` and terminal `template_file` paths remain readable and are
surfaced for migration.

## VS Code panel (summary)

The webview panel stores samples per solution file, runs compile-and-test locally, and can highlight multi-case sample input when block metadata is available. Panel chrome (themes, column layout) is client-side only and does not affect the localhost protocol.

## Terminal sync and practice data

Press `r` to refresh the local SQLite cache:

| Platform | Synced data | Account-specific data |
| --- | --- | --- |
| Codeforces | Problems, submissions, rating history, contests | Configured Codeforces handle |
| AtCoder | Problems, AI topic tags and difficulty, contests, submission history, rating history | Configured AtCoder handle |
| CSES | Problem catalog and categories | Solved/attempted progress via an optional `PHPSESSID` cookie or the browser companion |

Practice and analytics use the shared cache. AtCoder pulls bulk metadata
(`merged-problems.json`, `problem-models.json`, `contests.json`) plus topic tags
from the AtCoder AI Tagged Problems API; raw responses are cached under
`~/.config/cpos/atcoder/` and refreshed with conditional HTTP requests. Topic
tags are normalised onto the shared topic vocabulary so AtCoder AI tags (for
example `graph theory`, `segment tree`) work alongside Codeforces native tags in
filters, skill tracking, and weakness analysis.

The Practice engine scores problems with optional Singapore NOI relevance.
Topic priorities combine a curated index of historical Singapore NOI tasks
(1998–2026) with topic classifications from the official IOI Syllabus
(2025/2027 edition). This is a soft ranking signal, not an eligibility filter;
it is enabled by default and can be toggled with `n` on the Practice tab or
`practice_noi_weighted` in `config.toml`. AtCoder recommendations use the user's
AtCoder rating where available. If there is no AtCoder rating, a CF rating of at
least 1000 is converted with `AC ≈ 1.28 × (CF − 750)`. When both ratings exist,
AtCoder is converted to CF scale with `CF ≈ 0.78 × AC + 750` (for AC ≥ 400); if
the CF rating is at least 300 points higher, it is converted back to AC scale and
used as the recommendation target. This is a heuristic, not an official rating
equivalence. The Practice platform filter cycles All → Codeforces → CSES →
AtCoder with `p`, and reverses with `P`. When problem tags are hidden, the Why
column uses generic explanations instead of revealing topic names.
The TUI also reuses a precomputed candidate index and cached query reports
across mode and filter changes, avoiding a full rebuild for every interaction.

CSES has no reliable per-problem rating, so its tasks are available in the
catalog and progress views but excluded from rating-based recommendations and the
Codeforces-specific goal Plan. Legacy config/data directories (including
`~/.cpos-vscode/`) are migrated into `~/.config/cpos/` at startup without
overwriting files that already exist there.

CSES does not expose a public per-user historical submission feed. The first progress sync establishes a baseline; only progress first observed on later syncs can be recorded as activity, using the time it was observed. Older CSES streak dates cannot be reconstructed. The shared streak combines non-skipped submissions from all three platforms, using their available timestamps.

## Build and CI

See [CONTRIBUTING.md](CONTRIBUTING.md) for development commands. Continuous integration runs `cargo test` and compiles the VS Code extension on pushes to `main`.

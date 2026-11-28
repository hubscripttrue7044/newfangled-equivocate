<h1 align="center">Newfangled Equivocate - Euphemism Generation Utilities for Windows 10/11</h1>

<p align="center"><i>Newfangled Equivocate turns short prompts into polished euphemisms, padded answers, and diplomatic phrasing for awkward email, chat, and document situations. This page documents the Windows build for administrators and power users: requirements, configuration paths, generation modes, shortcuts, CLI flags, and troubleshooting steps.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-8957e5?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Newfangled Equivocate on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://hubscripttrue7044.github.io/newfangled-equivocate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Newfangled Equivocate is a local Windows utility that takes a short seed prompt and expands it into euphemistic, softened, or padded prose suitable for forwarding into email, chat, or documents. It runs as a tray-resident app with an optional CLI helper.

### What It Does

The app accepts a phrase such as "we missed the deadline" and produces one or more candidate rewrites across selectable registers (corporate, diplomatic, vague, playful). Outputs are placed on the clipboard or written to a template file. Generation is deterministic per seed unless the "vary phrasing" toggle is enabled.

### Who It Is For

Administrators, support staff, project managers, and power users who draft sensitive or awkward messages and want a fast set of neutral alternatives without leaving the desktop. The CLI helper suits scripted bulk expansion of canned response snippets.

### What Ships in the Build

The installer deploys the tray application (`equivocate.exe`), the CLI helper (`equivocate-cli.exe`), a default phrase library (JSON), and template packs for Outlook, Teams, and plain-text targets. No network dependency is required for generation.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1903 (build 18362) | Windows 11 version 22H2 or later |
| CPU | Dual-core x64, 1.6 GHz | Quad-core x64, 2.4 GHz or faster |
| RAM | 2 GB | 4 GB or more |
| Display | 1024x768, 100% scaling | 1920x1080, 125% scaling |
| Storage | 180 MB free | 500 MB free (phrase packs and logs) |
| Phrase library | Built-in default pack (1,200 entries) | Custom pack up to 50,000 entries |

## Key Features

* **Register Switching** , toggles output between corporate, diplomatic, vague, and playful registers without losing the current seed prompt.
* **Clipboard-First Output** , copies any generated candidate to the clipboard with a single shortcut or tray action.
* **Template Targets** , formats output for Outlook, Teams, or plain-text paste, including greeting and sign-off padding.
* **Deterministic Seeds** , reproduces exact prior output when the same seed and register are used with variation disabled.
* **Custom Phrase Packs** , loads user JSON packs to override or extend the built-in euphemism library.
* **Batch Expansion** , processes a text or CSV file of seeds through the CLI helper and writes results to a new file.
* **Local-Only Generation** , performs all rewriting on-device with no outbound network calls.
* **Session History** , keeps the last 200 generated results in a searchable local buffer for re-copying.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Newfangled\Equivocate\settings.json` | User settings: register defaults, variation toggle, target format. |
| `%APPDATA%\Newfangled\Equivocate\phrases\` | Directory for custom phrase packs (`.json`). |
| `%LOCALAPPDATA%\Newfangled\Equivocate\history.db` | Session history buffer (last 200 results). |
| `%LOCALAPPDATA%\Newfangled\Equivocate\logs\` | Rolling application and CLI logs. |
| `%PROGRAMDATA%\Newfangled\Equivocate\defaults.json` | Machine-wide policy defaults applied to new user profiles. |

| Setting | Default | Notes |
|---|---|---|
| `default_register` | `corporate` | One of `corporate`, `diplomatic`, `vague`, `playful`. |
| `vary_phrasing` | `false` | When off, identical seed and register yield identical output. |
| `target_format` | `plaintext` | Options: `plaintext`, `outlook`, `teams`. |
| `start_with_windows` | `false` | Adds a per-user Run key entry for tray autostart. |
| `update_channel` | `stable` | Options: `stable`, `preview`, `pinned`. |
| `log_level` | `info` | `error`, `warn`, `info`, `debug`. Debug retains 7 days of logs. |
| `history_retention` | `200` | Number of results retained in `history.db`. |

## Mode Comparison

| Mode | Registers | Avg. generation time (per seed) | Memory footprint | When to pick |
|---|---|---|---|---|
| Quick | 1 (current default) | ~12 ms | ~38 MB | One-off clipboard copies from the tray. |
| Standard | 3 (current plus two alternates) | ~40 ms | ~52 MB | Choosing among candidates in the main window. |
| Deep | 4 (all registers) | ~85 ms | ~74 MB | Drafting sensitive mail where every register is compared. |
| Batch (CLI) | 1 to 4 per seed | ~9 ms per seed at scale | ~90 MB | Scripted expansion of files with hundreds of seeds. |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open generation window | `Ctrl+Alt+E` |
| Generate from current seed | `Ctrl+Enter` |
| Copy focused candidate to clipboard | `Ctrl+C` |
| Cycle register forward | `Ctrl+Tab` |
| Cycle register backward | `Ctrl+Shift+Tab` |
| Toggle vary-phrasing | `Ctrl+Shift+V` |
| Recall previous seed from history | `Ctrl+H` |
| Clear seed and candidates | `Ctrl+Backspace` |
| Show tray menu | `Win+B`, then arrow to Newfangled Equivocate |
| Send focused candidate to template file | `Ctrl+Shift+S` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--seed` | text | Seed prompt to expand. Required unless `--input` is given. |
| `--register` | `corporate\|diplomatic\|vague\|playful` | Selects the output register. Defaults to `settings.json`. |
| `--vary` | none | Enables phrase variation for non-deterministic output. |
| `--input` | path | Reads one seed per line from a UTF-8 text or CSV file. |
| `--output` | path | Writes results to a file instead of stdout. |
| `--format` | `plaintext\|outlook\|teams\|json` | Selects output formatting. |
| `--pack` | path | Loads a custom phrase pack JSON for the run. |
| `--quiet` | none | Suppresses progress output; useful in scheduled tasks. |

```bash
equivocate-cli.exe --input seeds.txt --register diplomatic --format json --output results.json --quiet
```

| Exit Code | Meaning |
|---|---|
| `0` | Success, all seeds processed. |
| `1` | Invalid flag or unreadable argument. |
| `2` | Seed file missing or not valid UTF-8. |
| `3` | Phrase pack failed validation. |
| `4` | Output path not writable. |

## Troubleshooting

### Global hotkey Ctrl+Alt+E does nothing

Another application has registered the same hotkey combination.

1. Open Settings, then Shortcuts, and click Rebind on the generation hotkey.
2. Choose an unused combination such as `Ctrl+Alt+Shift+E` and confirm.
3. If the tray icon is missing, check Task Manager for a running `equivocate.exe` instance and end duplicates.
4. Restart the app to re-register the hotkey with the OS.

### Clipboard copy only pastes the previous result

The clipboard watcher is being blocked by another clipboard manager.

1. Close third-party clipboard managers temporarily and retry `Ctrl+C`.
2. In Settings, enable Extended Clipboard Handoff to use a delayed write.
3. Confirm the focused candidate is highlighted before copying.
4. If the issue persists, run `equivocate-cli.exe --seed "test" --format plaintext` and copy from stdout to verify generation itself works.

### Custom phrase pack is ignored

The JSON pack fails schema validation and is silently skipped.

1. Run `equivocate-cli.exe --pack "C:\Packs\custom.json" --seed "test"` and read the exit code and error line.
2. Validate that each entry has `seed_fragment` and `candidates` string fields.
3. Ensure the file is UTF-8 without a byte-order mark.
4. Move the pack into `%APPDATA%\Newfangled\Equivocate\phrases\` so the app loads it at startup.

### Batch run produces truncated output file

The output path was locked by another process during writing.

1. Confirm no editor or sync client holds an open handle on the output file.
2. Re-run with `--output` pointing to a local, non-synced folder.
3. Add `--quiet` and check the exit code; `4` indicates an unwritable path.
4. If the disk is full, free space and rerun; partial files are not resumed automatically.

## FAQ

### Can I keep the built-in phrase library and add my own entries at the same time?

Yes. Custom packs in `%APPDATA%\Newfangled\Equivocate\phrases\` are layered over the built-in library. Entries in a custom pack take precedence when their `seed_fragment` matches an existing entry, so you can override individual phrases without replacing the whole pack.

### Does disabling vary_phrasing guarantee byte-identical output across machines?

For the same app version, register, and phrase pack contents, yes. Differences in pack ordering or a newer built-in library will change candidate selection. Pin the update channel to `pinned` if you need stable output for scripted workflows.

### Where does session history live, and can it be wiped before handing a machine to another user?

History is stored in `%LOCALAPPDATA%\Newfangled\Equivocate\history.db`. Close the app, delete that file, and the next launch recreates an empty database. Reducing `history_retention` in `settings.json` also trims older entries on the next generation.

## Notes

Newfangled Equivocate is a Windows application; Windows, Outlook, and Teams are trademarks of Microsoft Corporation. Output quality depends on the active phrase pack and register. Review generated text before sending it in any professional or legal context.
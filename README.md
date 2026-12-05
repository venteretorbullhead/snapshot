<div align="center">

# snapshot

**See what an installer actually did to your system.**

[![build](https://github.com/venteretorbullhead/snapshot/actions/workflows/build.yml/badge.svg)](https://github.com/venteretorbullhead/snapshot/actions/workflows/build.yml)
[![license](https://img.shields.io/badge/license-MIT-2ea44f)](LICENSE)
[![platform](https://img.shields.io/badge/platform-Windows%20x64-0078d4)](#install)
[![size](https://img.shields.io/badge/binary-320%20KB-lightgrey)](#install)
[![dependencies](https://img.shields.io/badge/runtime-none-brightgreen)](#install)

[Install](#install) &middot; [Usage](#usage) &middot; [What gets flagged](#what-gets-flagged) &middot; [Limits](#limits) &middot; [Build](#build)

</div>

---

Installers are opaque. You click through four screens and something has written
files you never see, registered a service you never asked for, and added a task
that runs at login.

Process Monitor and Autoruns can show you this. They are built for people who
already know what they are looking at.

This is the version that tells you in plain words what changed.

<br>

<img src="docs/demo.gif" alt="snapshot in a terminal" width="720">

<br>

## Install

One file. No installer, no runtime, no DLLs, no dependencies.

**[Download snapshot.exe](https://github.com/venteretorbullhead/snapshot/releases/latest/download/snapshot.exe)** &mdash; 320 KB

```console
snapshot.exe
```

That is the whole installation.

## Usage

The common case needs no arguments:

```console
$ snapshot
```

Take a baseline, run the installer, press Enter.

For scripted use:

```console
$ snapshot before                 # save baseline to before.json
$ snapshot after                  # save current state to after.json
$ snapshot diff before.json after.json
```

Exit code is `0` on success, `2` on bad arguments or an unreadable file.

Watching a single folder instead of the whole machine:

```console
$ set SNAPSHOT_ROOTS=C:\Users\you\Downloads\some-installer
$ snapshot
```

## What it watches

<table>
<tr><td valign="top">

**Files**

```
%TEMP%
%APPDATA%
%LOCALAPPDATA%
C:\Windows\Temp
C:\ProgramData
C:\Users\Public
C:\Program Files
C:\Program Files (x86)
```

</td><td valign="top">

**State**

```
Run / RunOnce (HKLM + HKCU)
Services (ImagePath)
Scheduled tasks
```

</td></tr>
</table>

## What gets flagged

A flag is not a verdict. It means *read this line before you close the window*.

| Flag | Why it matters |
|---|---|
| `hidden file` | Installers do not hide their own output. Malware does. |
| `executable outside Program Files` | An `.exe` or `.dll` written to temp or appdata. |
| `points at a temporary location` | A Run key or service pointing somewhere a user can write. |
| `touches Defender settings` | Anything reading or writing antivirus policy. |
| `runs a shell` | `powershell`, `cmd /c` in a startup path. |

## Limits

Published on purpose, so nobody over-trusts it.

- **No network visibility.** It does not see connections. Planned.
- **Same-size edits are invisible.** It compares paths and sizes, not contents.
- **File budget.** `SNAPSHOT_MAX_FILES` (default 150,000) is split across the
  watched roots. A very large install can hit it; the count printed at the end
  tells you whether it did.
- **Noise is filtered.** `.log` files, empty `.tmp` files, and browser state
  (`leveldb`, `sentry`, `crashpad`, `GPUCache`) are skipped. They churn every
  second and would bury everything else.
- **Registry is read through `reg.exe`**, not the API. Slower, but the output
  stays parseable and the code stays small.
- **Windows only.** The whole point is Windows installer behaviour.

## Build

```console
$ cargo build --release
```

One binary. Two dependencies, both for JSON.

## Contributing

Four small files, no framework:

| File | Job |
|---|---|
| `src/main.rs` | argument parsing, the interactive flow |
| `src/capture.rs` | collect the state |
| `src/diff.rs` | compare two snapshots |
| `src/report.rs` | print the result |

Adding a new source of state is one function in `capture.rs` and one map in
`model.rs`. Pull requests that keep it that shape are welcome.

## License

MIT. Do what you want with it.

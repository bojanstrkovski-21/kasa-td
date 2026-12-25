# Благајна

## Overview

Desktop cash book for one organization. A password-protected file holds cash registers (каси), bank accounts, parties (лица), account codes (конта), and denar entries. Each register keeps its own numbered inflow and outflow series for the year. The window title is „Благајна“. Crate name is `blagajna`. Repo folder is `kasa-td`.

This is not `order-payments-2026` (the treasury payment orders program). Do not mix their databases or notes.

## Stack

- **Language**: Rust edition 2024. Toolchain pin: `stable-x86_64-pc-windows-gnu` (`rust-toolchain.toml`).
- **Framework / Tools**: eframe and egui 0.38, glow only (no wgpu). Treasury colors. Macedonian UI. Native file dialogs via `rfd`.
- **Key dependencies**: `rusqlite` 0.44 (bundled, serialize), `aes-gcm` 0.11, `argon2` 0.6, `zeroize`, `getrandom` 0.4, `chrono` 0.4.

## Conventions

- User-facing copy and errors stay in Macedonian. Colors match the treasury window: pale page, white cards, navy bar, gold line, blue buttons.
- Amounts are whole denars (`i64`), greater than zero. Display groups thousands with a space. The journal shows a signed amount and a running balance.
- Dates are `YYYY-MM-DD`.
- Entry numbers restart per cash register, direction, and calendar year. Shown as `КП-001` (каса-прими) or `КИ-001` (каса-исплати). The form shows the next number. After a save the bar says „Зачувано КП-001“ and the next empty form already shows the following number. Each series counts on its own.
- The open book is an in-memory SQLite database. The file on disk is only the encrypted blob. Schema marker is `meta.schema = 2`. Opening an older file adds the `class` column and rewrites Ministry names.
- A filled „Ново лице“ or „Ново конто“ reuses a row with the same name or code, or inserts one. Empty new-fields use the combo selection.
- A successful new register, entry save, or delete writes the file immediately. „Заклучи“ drops the session and does not write again.
- Session status lives in this file. Durable layout lives in `memory/`. On „end session“, update Current State, Next Steps, and Recent Work here, and keep `memory/` in step.

## Constraints

- Windows desktop only. Do not add a server, a web UI, or a second database.
- Do not store the password, the derived key, or plaintext SQLite bytes in the repo, logs, or these docs.
- Do not change the `BLG1` layout, Argon2id parameters, or AES-256-GCM without an explicit format decision.
- `reference/*.mdb` is gitignored. No Access importer exists. Do not commit those files.
- `New folder/` stays in the repository. It holds the user's local notes. Do not delete it, move it, or gitignore it. The user deletes it when it is no longer needed.
- Do not run `push.ps1`. The user publishes to `https://github.com/bojanstrkovski-21/kasa-td.git`. Git init, commit, push, branch, and tag only when asked.
- Working rules shared across tools stay in `~/.agents` (confirm-first, session start and end).

## Frozen Files

None.

## How to Run

```powershell
cargo run
cargo test
```

`cargo run` opens the GUI. Create or open a `.db` file, then enter the password. A new file asks for the password twice.

## Current State

`main` still matches `origin/main` at `5ba5f9a` („Update blagajna“). The session work is uncommitted.

What the code does:

- Start screen: new file or open file, then password. There is no remembered path.
- Session: navy bar, gold line, white cash-register card, entry form, journal. Colors are the treasury set (page `243,246,250`, navy `20,52,92`, gold `226,172,52`, blue `32,92,152`).
- Directions on screen are каса-прими and каса-исплати. Numbers are `КП-001` and `КИ-001`. The konto dropdown searches class 4 and class 7 together, by code or name. Either class saves on either direction.
- Kontos are the Ministry list in `data/konta_seed.csv`: 393 class-4 and 592 class-7 accounts, full official names. Opening a book inserts missing codes and rewrites a Ministry code to that name.
- File bytes: `BLG1`, 16-byte salt, 12-byte nonce, AES-256-GCM ciphertext. Key is Argon2id, 19 MiB, 2 iterations, parallelism 1, 32-byte output. Save writes `*.tmp`, renames the old file to `*.bak`, then renames the temp into place.
- Editing an entry keeps its number. A year or direction change that would collide with another number is rejected.
- The konto control is a dropdown. Click it, type a code or part of a name, and both class 4 and class 7 are in the same list. A chosen konto from either class saves on каса-прими and on каса-исплати. The database column `konto.class` remains. The `Konto` struct the window uses does not load it.
- `cargo build` on 2026-12-25 finished with no warning. `cargo test`: 4 passed (numbering, Ministry names, either class on either direction, wrong password). Not committed. Not pushed.

The old access violation in `New folder/greski.txt` came from eframe's default wgpu backend. The app now uses glow only.

## Next Steps

1. One main book file for every account and cash register. Opening the program should go to that file, not ask for a path each time. The first launch creates it. Later launches open it with the password.
2. A ministry konto code or name changes only when the government list changes. A used konto is not deleted by hand. The program does not yet rename a code when the ministry replaces one code with another.
3. Municipalities come later, for people. The user will add them.
4. Print and reports come at the end.
5. Calculator, then the NBRM rate list. The calculator is a small denar window: digits, plus, minus, clear, and a button that puts the result into „Износ“. The rate list downloads one day from the National Bank public list (`GetExchangeRate`, JSON) and stores it in the book. Foreign amount times the middle rate, divided by the nominal, rounded to whole denars, can fill „Износ“. No download on launch. The state-organ list (`GetExchangeRates`) is a separate choice, not the default.
6. The GNU toolchain still needs `dlltool` and `gcc` on `PATH`. The rustup copy of `dlltool` cannot assemble import libraries by itself.

## Recent Work

- 2026-12-25 — End of session. One konto dropdown searches class 4 and class 7 by code or name. Either class saves on каса-прими and on каса-исплати. `Konto` no longer carries `class` in the window; the column stays in the database. `cargo build` is clean. `cargo test`: 4 passed. Work is uncommitted in `D:\My Backups\Bojan\bazamdb`. Do not push unless asked.
- 2026-12-24 — `New folder/` stays in the repository until the user deletes it. Do not treat it as clutter.
- 2026-12-24 — End of session. Glow renderer, Ministry kontos, каса-прими / каса-исплати, automatic `КП` / `КИ` numbers, treasury colors. Next build is one main book file. `cargo test`: 3 passed.
- 2026-12-24 — Kontos now come from the Ministry list in `order-payments-2026`: 393 class-4 and 592 class-7 accounts, full official names. `cargo test`: 3 passed.
- 2026-12-24 — Manual check: one inflow and one outflow saved. The file dialog on every open is the next change. One book file holds all accounts.
- 2026-12-24 — Switched eframe to glow, and loaded Segoe UI, matching `order-payments-2026`. The glow build stayed up. `cargo test`: 2 passed.
- 2026-12-24 — Added `PROJECT.md` and `memory/` from the current code, using the `~/.agents` project-doc and memory layout.
- 2026-12-24 — App commits on `main`: `6d983eb` starting app, `e4a2cf5` crash note in `New folder/greski.txt`, `5ba5f9a` blagajna update.

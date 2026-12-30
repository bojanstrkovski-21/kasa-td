---
name: project-kasa-td
description: kasa-td — Благајна desktop cash book; Rust egui glow; encrypted SQLite file; user pushes
metadata:
  type: project
---

`D:\Raboti E\kasa-td` is a Windows desktop cash book. Window title „Благајна“, crate `blagajna`. It is not `order-payments-2026`. Remote `https://github.com/bojanstrkovski-21/kasa-td.git`, branch `main`. The user runs `push.ps1`. Do not commit or push unless asked. Do not run `push.ps1`.

Session log is `PROJECT.md` in the repo. This file is the durable layout note. Keep it identical in `D:\Raboti E\kasa-td\memory\project-kasa-td.md` and `~/.agents/memory/project-kasa-td.md`.

Rust edition 2024. Toolchain pin `stable-x86_64-pc-windows-gnu` in `rust-toolchain.toml`. That channel name works only when the GNU toolchain is installed. `dlltool` and `gcc` must be on `PATH`; the rustup copy of `dlltool` cannot assemble import libraries by itself. UI is eframe/egui 0.38 with `default-features = false` and features `glow`, `default_fonts`, `clipboard`, plus `renderer: Glow`. Do not enable wgpu. Segoe UI is loaded from `C:\Windows\Fonts\segoeui.ttf` when that file exists. Colors match the treasury window: page `243,246,250`, card white, line `204,214,227`, text `30,38,48`, muted `90,106,126`, navy `20,52,92`, gold `226,172,52`, blue `32,92,152`. Sources are `src/main.rs`, `src/db.rs`, `src/crypto.rs`.

The open book is in-memory SQLite (`rusqlite` bundled + serialize). Schema `meta.schema = 2`. The `konto` table has a `class` column (`4` or `7`). The `Konto` struct used by the window is `id`, `code`, and `name` only. Tables: `account`, `kasa`, `party`, `konto`, `entry` (`in`/`out`, `YYYY-MM-DD`, number, party, konto, whole denars, note). Unique index on kasa + direction + year + number. Balance is inflows minus outflows. On-screen directions are каса-прими (`in`, prefix `КП`) and каса-исплати (`out`, prefix `КИ`). The konto control is a dropdown. Click it and type a code or part of a name. Class 4 and class 7 are searched together. Either class saves on either direction. The form shows the next number. A save reports „Зачувано КП-001“ and the next entry is one higher. Each series is separate and restarts each calendar year.

Kontos are the Ministry of Finance list copied from `order-payments-2026` `extracted/ministry/konta_seed.csv` into `data/konta_seed.csv`. 393 class 4 and 592 class 7. The stored name is the full official name. Opening a book inserts any missing code and rewrites a Ministry code to that name. A used konto is not deleted by hand. A code or name changes only when the Ministry list changes. The program does not yet rename a code when the Ministry replaces one code with another.

On-disk file is not raw SQLite. Magic `BLG1`, 16-byte salt, 12-byte nonce, AES-256-GCM ciphertext. Argon2id key: 19 MiB, time 2, parallelism 1, 32 bytes. Save is atomic via `.tmp` and `.bak`. A wrong password or a bad file returns the Macedonian error and does not open. „Заклучи“ drops the session without another write. Successful register, entry, and delete calls save immediately. Opening also writes, so an old book receives the Ministry list on disk.

`reference/*.mdb` is gitignored. There is no importer. Keep the original base outside the repo. Later, `reference/` also holds the document models and the institution logo. The 2026-12-24 access violation was the wgpu backend; glow stays up. The working copy is `D:\Raboti E\kasa-td` at `7a72bb8`. The clone `E:\Raboti 2\Projects\kasa` was removed on 2026-12-30. The user entered one inflow and one outflow without a crash on 2026-12-24.

The konto popup, uncommitted in `src/main.rs`, moves with Up and Down, chooses with Enter, and chooses with Space only after an arrow key. `cargo check` passed on 2026-12-30. The window was not clicked through.

Next change: one main book file for all accounts. The start screen must not ask for a path on every launch. First launch creates the file. Later launches open it with the password.

Agreed shape, not built. A left sidebar has Благајна and Подесувања. Благајна lists касови извештаи, one per month, numbered 1 through 12. Каса-прими and каса-исплати are documents inside that month. Their numbers are separate and run from the first document of the year through December. The entry form opens as a panel inside the app. Row menus are Печати, Измени, and Избриши. Deleting a non-empty извештај asks Да / Не and a 15-second count ends on Не. A regular user can add, correct, and remove one document, and can print. Only an admin deletes a whole извештај or changes users, the institution, the контен план, the logo, the default сметка, type, or theme. Only an admin adds or edits a конто when the Ministry changes the law.

Подесувања holds Клиенти, the контен план (subtabs 400 and 700), the institution, and system settings. Клиенти is one table. Лице shows ЕМБГ and компанија shows ЕДБ plus ЕМБС. ЕМБГ and ЕДБ share one 13-character field. ЕМБС is 7 characters. Street is typed. City and postal code are chosen by typing and selecting, and the city fills the postal code. The institution uses the same fields, with Генералии and Сметки. An optional logo is SVG or PNG, shown at 42 mm by 16 mm on every извештај and on the yearly summary. A raster file needs at least 1000 px on the long side.

Type defaults are size 12, weight 400, line height 1.25, word spacing 0, letter spacing 0. The theme list is Како оперативниот систем, temen (dark), svetol (light), arch-boki-dark (dark, the default), and arch-boki-light (light). The OS choice uses the matching arch-boki theme. A theme change previews and asks Да / Не, 15 seconds, then Не. Print and PDF come after the paper models. Excel uses that same form. Then the denar calculator and the NBRM public list (`GetExchangeRate`, JSON), middle rate, whole denars, no download on launch. `GetExchangeRates` is not the default.

The source does not need the GNU toolchain. `rust-toolchain.toml` still pins `stable-x86_64-pc-windows-gnu`. MSVC plus Visual Studio Build Tools compiled bundled SQLite on 2026-12-30. Do not switch the pin until asked. `install-deps.ps1` still installs MSYS2 MinGW. The user does not want setup to go through pacman.

Build and check with `cargo run` and `cargo test`. Close a running window before building. Never write passwords, keys, or plaintext database bytes into the repo. Do not commit `target-gnu/` or `target-msvc/`. `New folder/` stays in the repository. Do not delete it, move it, or gitignore it. The user deletes it when it is no longer needed.

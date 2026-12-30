# AGENTS.md — TrackBridge

## Communication
- Reply in Russian unless asked otherwise.
- Write code, comments, identifiers, and commit messages in English.
- Keep responses concise; minimize extra tool calls and context reads.

## Quota-aware coordination
- For substantial work, let the agent with clearly more remaining quota lead planning and implementation when comparable quota information is available. If Antigravity has the larger budget, give it the lead and keep Codex focused on integration, review, and actions that require workspace permissions.
- Keep small tasks with the active agent. If quotas are close or cannot be compared, stay with the current lead. Avoid repeated quota checks or handoffs unless they would change who can finish the work.

## Skill Usage
- When you start applying a skill, tell the user in a brief progress update. Name the skill and explain why it applies to the current task. Do the same for any skill you start using later.
- For example, mention `frontend-design` when applying it to UI design or `systematic-debugging` when applying it to investigate a bug.

## Stack & Structure
- **Desktop shell & backend**: Tauri v2 + Rust (`src-tauri/Cargo.toml`, edition `2024`, binary `TrackBridge`, lib `trackbridge_lib`).
  - Key deps: `tauri` 2 (`tray-icon`), `tauri-plugin-dialog`, `tauri-plugin-clipboard-manager`, `ureq` (`native-tls`, `json`), `tungstenite`, `serde`/`serde_json`, `windows`/`windows-sys`, `chrono`, `rsa`/`sha2`/`zip`.
  - Config: `src-tauri/tauri.conf.json`, `src-tauri/capabilities/`.
- **Frontend**: React 18 + TypeScript + Tailwind CSS v3 + Vite (`package.json`, `src/`).
  - Folders: `src/components/`, `src/lib/`, `src/store/`, `src/styles/`, `src/types/`, `src/views/`.
  - Design guidelines: `DESIGN.md` (read only when doing UI/design changes).
- **Tooling & docs**: `build.ps1`, `tools/check.ps1`, `tools/sign-update.ps1`, `tools/smoke.py`, `README.md` (EN), `README.ru.md` (RU), `CHANGELOG.md`, `VERSIONING.md`.

## Context & Token Savings
Do **not** read, search, or list these unless the task explicitly requires it:
- `node_modules/`
- `.rust-tools/`
- `src-tauri/target/`
- `dist/`, `dist-release/`
- `archive/`
- `assets/*.png`, `assets/*.jpg`

Prefer targeted file reads over scanning whole directories.

## Build, Checks & Git Rules
- **Do not** run `build.ps1`, `tools/check.ps1`, `cargo build`, `npm run build`, or `tools/smoke.py` automatically — only when explicitly requested.
- When a release build is explicitly requested:
  `powershell -ExecutionPolicy Bypass -File .\build.ps1`
  (Pass `-SkipChecks` / `-SkipSmoke` / `-SignUpdate` only if requested; artifacts go to `dist-release/`.)
- Keep `src-tauri/Cargo.lock` and `package-lock.json` consistent when changing dependencies.
- **Versioning**: Keep `package.json` and `src-tauri/Cargo.toml` versions aligned and follow `VERSIONING.md`.
- **Git identity**: `Rub1nchik702 <347066126+Rub1nchik702@users.noreply.github.com>`.

## Recent Handoff Context (Post-1.17.0 Hardening)
Recent quality/hardening pass (verified with `tools/check.ps1` and `tools/smoke.py` — note: release `.exe` in `src-tauri/target/release/` was not rebuilt since no release build was requested):

- **Updater limits & panic safety (`src-tauri/src/update.rs`)**: unified `MAX_MANIFEST_BYTES`, `MAX_SIG_BYTES`, `MAX_ARCHIVE_BYTES` (`48 << 20`), and `MAX_ENTRY_BYTES` (`40 << 20`) to resolve a `48 MiB` (`prepare`) vs `30 MiB` (`checked`) mismatch, and replaced `.unwrap()` calls with `.context(...)`.
- **Profile safety & active-order cap (`src-tauri/src/profile.rs`, `queue.rs`, `player.rs`, `orders.rs`, `runtime.rs`)**: extracted `MAX_ACTIVE_VIEWER_ORDERS = 3` (shared between enforcement and bilingual quota messages) and added `Profile::orders(&self) -> &[Value]` to remove panicking `.as_array().unwrap()` reads across runtime paths.
- **Backend error i18n (`src-tauri/src/language.rs`)**: included `Ё`/`ё` in Cyrillic detection (`is_cyrillic`) and added RU translations for settings validation errors (`Invalid viewer limit`, `Invalid queue limit`, `Invalid selection timeout`, `Unknown setting`).
- **UI localization discipline (`src/lib/i18n.ts`, `src/views/ModerationView.tsx`, `src/views/SetupWizardView.tsx`)**: moved inline v1.17.0 RU/EN strings (soft queue limit, lock/editable badge, `FirstRequest` wizard tracker) into `DICTIONARY`, and documented the 3-active-requests cap in `viewerQuotaHint`. Keep new UI copy in `src/lib/i18n.ts` rather than inline `lang === 'en'` ternaries.
- **Headless UI smoke test fix (`tools/smoke.py`)**: updated for the v1.17.0 nav where Setup Wizard is hidden once configured (3 top-bar tabs initially; opened from Settings, which reveals the 4th tab) and scoped modal selectors to `[role="dialog"][aria-modal="true"]` so `Titlebar.tsx`'s hidden status popover (`role="dialog"` without `aria-modal`) is not matched instead of `EventLogModal`.
- **Portable Python lookup (`build.ps1`)**: replaced the hardcoded user-specific Python path with `Join-Path $env:LOCALAPPDATA 'Programs\Python\Python312'` (UTF-8 BOM preserved for `tools/check.ps1`).
- **Design spec sync (`DESIGN.md`)**: updated outdated `v1.15.4` notes to match `v1.17.0` behavior.

### Deferred Architectural / Dependency Items (Await User Approval)
- Migrating `Order` / `Prefs` in Rust from raw `serde_json::Value` to typed serde structs.
- Moving blocking HTTP/OAuth calls off the single-threaded `Engine::run` loop in `src-tauri/src/runtime.rs`.
- Bundling `Manrope` / `PT Mono` fonts locally, tightening CSP in `src-tauri/tauri.conf.json`, and refreshing legacy `THIRD-PARTY-NOTICES.txt` (still references old `.NET Framework` / `NAudio`).
- Adding Vitest unit tests for frontend queue/ETA/draft logic.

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

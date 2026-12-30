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

## Session handoff

Codex and Antigravity should read the latest handoff before starting. At the end of a substantive task, replace the bullets under "Latest work" in place. Include the version, relevant files, checks and next action. Keep it short, omit secrets and use Git history for older work. Do not create additional handoff files.
Keep new UI strings in `src/lib/i18n.ts`.

### Latest work
- 1.17.1 saves successful YouTube choices per Twitch channel in the encrypted profile. See `orders.rs`, `profile.rs` and the restart test in `runtime.rs`. Recheck availability, moderation and duplicates on reuse.
- Playback tracking uses the current item and its original URI. Queue removal alone must never mark a request played. Settings links to GPL-3.0-only. Both guides use the new bilingual screenshots.
- `queue.rs` shares ordering between chat and the desk. In `runtime.rs`, saving may trim history and shift indices. Use the channel and request ID after saves. Storage errors during player polls stop intake.
- Passed Rust fmt, Clippy with warnings denied, 32 library tests, TypeScript, Git whitespace and documentation checks. For live QA, try 愚カシイ機械 and 【Ado】Bad Apple!! Cover, repeat a manual pick after restart, check relinking and queue removal, then test Mark as played and Select all.
- Windows CI produces manual installs. For a stable updater release, follow `docs/UPDATES.ru.md` and the build rules above.

### Deferred Architectural / Dependency Items (Await User Approval)
- Migrating `Order` / `Prefs` in Rust from raw `serde_json::Value` to typed serde structs.
- Moving blocking HTTP/OAuth calls off the single-threaded `Engine::run` loop in `src-tauri/src/runtime.rs`.
- Bundling `Manrope` / `PT Mono` fonts locally and tightening CSP in `src-tauri/tauri.conf.json`.
- Adding Vitest unit tests for frontend queue/ETA/draft logic.

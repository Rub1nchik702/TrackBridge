# Version policy

All versions use three-component semantic versioning (`X.Y.Z`), enforced by `tools/check.ps1` (`^\d+\.\d+\.\d+$`) across `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`. Feature releases increment the minor version, for example `1.9.0` to `1.10.0`. Functional fixes as well as interface and design fixes increment the patch version, for example `1.11.0` to `1.11.1`. Major compatibility changes increment the major version.

Four-component versions (for example `1.9.0.1`) belong to project history and are no longer used for new releases.

As requested by the author, official stable releases starting with `1.9.0.1` have no beta suffix and are published as regular GitHub releases with the Latest label. GitHub releases require a version tag; that tag is retained for downloads and automatic updates. The main README is English; Russian is `README.ru.md`.

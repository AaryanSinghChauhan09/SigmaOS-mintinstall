# SigmaOS-mintinstall Wiki

`SigmaOS-mintinstall` is the SigmaOS curated software catalog and `.deb` / Flatpak installer frontend (`sigmaos-mintinstall`).

## Implemented Features

- `search` & `show`: Curated catalog filtering by keyword, category, and backend (`deb`, `flatpak`) with verified-first ranking.
- `install` & `remove`: Safe `--dry-run` default command planning with `--apply` audit logging and `--json` output.

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`4/4` AAA integration tests passing)

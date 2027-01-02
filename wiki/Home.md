# SigmaOS-mintinstall

SigmaOS curated software catalog & Flatpak/deb installer frontend

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `mintinstall`, `software-catalog`, `flatpak-deb-frontend`
- **Depends on:** `SigmaOS-packages`, `SigmaOS-apt-cache`
- **Test evidence:** `cargo test --offline (5 AAA integration tests: catalog search & verified ranking, ID & path traversal validation, dry-run/apply install/remove planning, missing entry guard, local .deb/.flatpakref single-package handler)`
- **Next milestone:** Wire live Flatpak remote metadata cache and desktop GUI launcher

## Overview

SigmaOS curated software catalog & `.deb` / Flatpak installer frontend (`sigmaos-mintinstall`).

## Capabilities

- **Curated Catalog Parser & Search (`search`, `show`):** Filters entries by keyword, category, and backend (`deb` or `flatpak`), ranking verified entries first.
- **Unified Install / Remove Planner (`install`, `remove`):** Validates `.deb` package names and reverse-DNS Flatpak IDs, defaults to `--dry-run`, and supports `--apply` and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-packages](https://github.com/AaryanSinghChauhan09/SigmaOS-packages) — declared dependency
- [SigmaOS-apt-cache](https://github.com/AaryanSinghChauhan09/SigmaOS-apt-cache) — declared dependency

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-mintinstall)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)

# SigmaOS-mintinstall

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

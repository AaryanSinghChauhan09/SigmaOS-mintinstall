---
name: sigmaos-mintinstall-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-mintinstall.
---

# SigmaOS-mintinstall — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-mintinstall` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-mintinstall` |
| **Kebab** | `mintinstall` |
| **Description** | SigmaOS curated software catalog & Flatpak/deb installer frontend |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | Package Management |
| **Language** | rust |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | "mintinstall", "software-catalog", "flatpak-deb-frontend" |
| **Depends on** | "SigmaOS-packages", "SigmaOS-apt-cache" |

## 2. Current Status

- **Working State:** Implemented
- **Maturity:** Implemented
- **Test Evidence:** cargo test --offline (5 AAA integration tests: catalog search & verified ranking, ID & path traversal validation, dry-run/apply install/remove planning, missing entry guard, local .deb/.flatpakref single-package handler)
- **Next Milestone:** Wire live Flatpak remote metadata cache and desktop GUI launcher
- **CI Workflows:** component-ci.yml
- **Git State:** Run `git status` / `git log @{u}..HEAD`

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Installer-Specific Rules
- **Dry-Run Default:** Every destructive disk/package operation requires `--dry-run` planning first and explicit confirmation (`--destructive` + `--confirm-disk <DEV>` or equivalent) to execute.
- **Preseed Parity:** Unattended-install answers must map 1:1 onto the `SigmaOS-installer-config` schema and the d-i `preseed.cfg` in `SigmaOS-ISO`; keep field names stable once shipped.
- **Firmware Coverage:** Detect UEFI vs BIOS automatically; support both ESP and BIOS boot paths; never overwrite an existing bootloader without confirmation.
- **Encryption:** Offer LUKS2 full-disk encryption on Debian targets; never store passphrases in config files — env/secret manager only.
- **Package Authority:** Debian targets install via apt/dpkg only; Arch targets via pacman — never mix package managers in one code path.
- **Recovery & Safety:** Refuse to run against the live/installer environment or mounted target disks; every failure path must exit deterministically for CI.

### 3.3 Build & Test Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| dpkg 1.22 / apt 2.x (Debian trixie) | deb822 sources, .deb archive handling, package database | SigmaOS-dpkg, SigmaOS-apt exist | Differential test parity with dpkg 1.22 / apt 2.x | Maintain per-release dpkg/apt differential test parity |
| debconf (Debian) | Frontend/backend wire protocol, selections store, question database | SigmaOS-debconf exists | template expansion + gettext integration | Complete debconf template expansion and gettext support |
| mmdebstrap (Debian) | Debian-compatible rootfs bootstrap, cross-arch QEMU staging | SigmaOS-mmdebstrap exists | Live package installation in isolated disposable environment | Verify live package installation in disposable environment |
| debian-installer / d-i (Debian) | Preseed unattended install, UEFI+BIOS, LUKS2 encryption | SigmaOS-live-installer exists | Full debian-installer parity for preseed and partitioning | Add LUKS2, UEFI+BIOS, and full preseed support |
| live-build (Debian) | Reproducible live ISO build with SOURCE_DATE_EPOCH | SigmaOS-ISO exists | Deterministic squashfs/xorriso output, snapshot.debian.org pinning | Enforce reproducible builds with pinned timestamps |
| pacman/libalpm (Arch) | Package install/remove, dependency resolution | SigmaOS-packages exists | Deterministic dependency planning | Complete dependency solver |
| nix/nixpkgs | Declarative package manifests | Planned | No locked-input reproducible builds | Enforce locked inputs |

## 5. Verification Gate (before any commit)

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-mintinstall`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-mintinstall-maintenance/SKILL.md
Load: skills/sigmaos-mintinstall-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.

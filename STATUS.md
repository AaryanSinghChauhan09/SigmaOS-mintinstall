# SigmaOS-mintinstall — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS curated software catalog & Flatpak/deb installer frontend
- **Category / Domain:** `system` (Live Image, Installer, Preseed & First-Run Polish)
- **Primary Language:** `Rust` · **Source Files:** 2 (468 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `mintinstall`, `software-catalog`, `flatpak-deb-frontend`
- **Depends On:** `SigmaOS-packages`, `SigmaOS-apt-cache`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-mintinstall-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Debian debian-installer/live-build/mmdebstrap, LMDE/Linux Mint welcome/mintstick/mintlocale, Ubuntu/Pop!_OS HWE & PipeWire, Tails ephemeral /run credentials, MX Linux live persistence.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Wire live Flatpak remote metadata cache and desktop GUI launcher
- **Test evidence:** cargo test --offline (5 AAA integration tests: catalog search & verified ranking, ID & path traversal validation, dry-run/apply install/remove planning, missing entry guard, local .deb/.flatpakref single-package handler)
- Declared next milestone: Wire live Flatpak remote metadata cache and desktop GUI launcher
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->

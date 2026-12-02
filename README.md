# mavericks-core

Toolkit-independent shared Rust libraries for the **Mavericks** Linux Desktop Environment.

## Crates

- `mavericks-design` — Design tokens (radii, spacing, colors, metrics) and base GTK-compatible CSS generator.
- `mavericks-motion` — Frame-rate-independent analytical damped-spring physics solver and motion presets.
- `mavericks-ipc` — Transport-agnostic data contracts (`HandoffState`, compositor control schemas, normalized global menu models).
- `mavericks-config` — Typed configuration schema and TOML serialization.

> **Architectural Rule:** None of the crates in `mavericks-core` may depend on `gtk4`, `glib`, or `libadwaita`. They are shared across `mavericks-shell`, `mavericks-session`, and `mavericks-compositor`.

## Scripts

```bash
./scripts/test-all.sh
./scripts/lint-all.sh
```

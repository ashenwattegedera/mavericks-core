# mavericks-core Documentation

`mavericks-core` provides the shared, toolkit-independent domain models and math used across all Mavericks components:

- **No UI toolkit dependencies:** Crates here must never depend on `gtk4`, `glib`, `gio`, or `libadwaita`, ensuring `mavericks-compositor` (Smithay) and `mavericks-session` (auth/logind) can link them directly without pulling in GTK.
- **No transport coupling in `mavericks-ipc`:** `mavericks-ipc` defines versioned, serializable contracts (`HandoffState`, `CompositorCommand`, `MenuModel`), while D-Bus (`zbus`) or Wayland protocol adapters live in the consuming services.
- **Analytical spring physics in `mavericks-motion`:** Uses closed-form damped harmonic oscillator equations so animations remain deterministic and stable even across large frame drops or variable refresh rates (60/120/144 Hz).

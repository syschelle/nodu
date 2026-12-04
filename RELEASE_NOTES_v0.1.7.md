# nodu v0.1.7 – Personal worklist columns

Unsigned development preview; not for clinical use.

- Start maximized with a requested Full HD normal window size (1920×1080), respecting OS work-area limits.
- Retain the native worklist table and existing dark/light design.
- Fit all default columns at typical Full HD scaling, without a horizontal scrollbar when they fit.
- Drag column headers to reorder, resize at their right edges, right-click a header to restore defaults.
- Keep the selection checkbox fixed and preserve sorting, virtual rows and patient details.
- Persist column order and widths per local OS account; old configuration remains compatible.
- Fix clipped patient detail lines and add regression tests.

No new dependencies. Central Keycloak-user profile sync is planned, not implemented. CI and manual Windows visual verification pending.

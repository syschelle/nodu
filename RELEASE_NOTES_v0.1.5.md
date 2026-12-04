# nodu v0.1.5 – Responsive worklists and improved contrast

Unsigned development preview; not for clinical use.

- Improve light-mode contrast, text readability, row striping and button styling.
- Use adaptive full-width table columns, a fixed header, compact virtualized rows and horizontal scrolling when necessary.
- Collapse saved-list search criteria by default and show the actual applied criteria in a compact localized summary; distinguish pending changes.
- Expand the free-text search bar to use available space, retain user-defined groups, favorites, dark/light and DE/EN preferences.
- Keep existing local configuration files compatible and retain automatic Windows x64 build and checksum publishing.

New unit tests cover summary, column sizing and collapse behavior. CI and manual Windows DPI/layout testing pending. Synthetic test data only. No live DICOM queries, authentication or clinical functionality.

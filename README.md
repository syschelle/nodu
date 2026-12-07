# nodu

Native Rust PACS client and future Kubernetes management service for vendor-neutral DICOM services.

**Status: v0.1.6 development prototype. Not for clinical use.**

The governing requirements are in [NODU_DREHBUCH.md](NODU_DREHBUCH.md) (v1.3).

The native client uses egui/eframe and wgpu. It provides a native PACS worklist shell with German/English, near-black dark and light themes, grouped personal filters, favorites, a collapsible sidebar, configurable criteria, AND/OR matching, free-text search and a sortable study table using synthetic data. Server settings remain in a separate dialog with IP/FQDN and optional ports. Worklists and UI preferences are stored separately in the user-local worklists.json; existing settings.json remains compatible. Enter synthetic test data only. The demo date is fixed at 2026-12-04; no live query or reporting status is available. No network connections, DICOM display, authentication, installer or central configuration enforcement exist yet. Windows software rendering fallback and Apple Silicon/Metal validation remain pending.

## Build and test

With Rust stable installed:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p nodu-client
```

On Windows x64:

```powershell
cargo build --release -p nodu-client --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\nodu.exe
```

GitHub Actions uploads the unsigned development executable and SHA-256 checksum as `nodu-windows-x64` after successful CI. Extract the artifact and run only on a test workstation. Windows release builds use the GUI subsystem and do not open a separate console. Local debug builds retain a console for startup diagnostics. Persistent startup logging is pending.

Settings are stored in the user's configuration directory (Windows: `%LOCALAPPDATA%\nodu\settings.json`). They contain endpoints and UI preferences only. Do not enter credentials or patient information. All three hosts must be valid before saving.

Target platforms: Windows 11 x86_64, macOS 26+ Apple Silicon; Linux x86_64 for the future Kubernetes service. No licence has been selected; keep the repository private.


## Download development releases

After successful CI, a maintainer may tag the approved main commit with its exact workspace version (for example `v0.1.5`). Pushing that tag triggers the normal test and Windows build jobs, followed by the release publication job. The tag must match the Cargo workspace version and have a matching `RELEASE_NOTES_vX.Y.Z.md` file. The tagged commit must be in main history. The workflow verifies the downloaded EXE checksum and publishes `nodu.exe` and `nodu.exe.sha256` under [GitHub Releases](https://github.com/syschelle/nodu/releases) as an unsigned development prerelease. It never replaces an existing release automatically. Ordinary pushes and pull requests continue to produce temporary Actions artifacts only. Publication requires repository policy to allow the workflow's contents-write permission.

Example, after approving and merging the release workflow and confirming the current version:

```sh
git checkout main
git pull --ff-only
git tag -a v0.1.5 -m "nodu v0.1.5"
git push origin v0.1.5
```

Do not move an existing tag. Do not tag an unapproved commit. Clinical releases require a separate validated and signed release process.

The worklist uses a native egui_extras 0.37 table with adaptive column widths, compact virtualized rows and a fixed header. Narrow windows retain all columns through horizontal scrolling. Saved lists initially collapse the search editor; its one-line summary describes the applied criteria only. New searches open the editor. Both themes use the same logical layout and larger text sizes. No real DICOM connections are implemented.

Version 0.1.6 compacts the toolbar, uses painted settings/favorite/sex icons, color-only connection indicators with tooltips, a language dropdown, an applied-criteria summary without a count prefix, and a padded footer. Patient age is calculated on the fixed synthetic demo date (2026-12-04); no real connection status or clinical data is available yet. All service dots are red until connection handling is implemented.

Version 0.1.7 starts maximized with a requested 1920×1080 logical-point normal window. The existing native worklist table retains its appearance, sort buttons and virtual rows. Default columns fit a Full HD desktop at typical scaling; horizontal scrolling is created only on actual overflow. Drag a header to reorder, drag its right edge to resize, or right-click a header to reset columns. Column layout is stored per OS account in worklists.json; future authenticated profile sync is not implemented. Small displays and OS work-area limits are respected.

Version 0.1.8 uses a single flat gray table header with centered captions and subtle column dividers in both themes. Resize and reorder previews update the actual header and data cells during pointer movement; only the final layout is saved on release. Escape cancels the gesture. Existing local layouts, sort behavior, row height, selection, and Full HD sizing are retained. Automatic horizontal scrolling while dragging beyond the visible viewport is not implemented.

Version 0.1.9 selects the leftmost monitor currently running at exactly 1920×1080 physical pixels. If none matches, it prefers the primary monitor, then the leftmost valid monitor. The native window is positioned before maximizing, using physical desktop coordinates (including negative coordinates). The restored window starts at 1000×700 logical points, with the existing minimum size retained. Monitor resolution and OS scaling are never changed. Window positioning is best-effort and subject to the OS/window manager.

Version 0.1.10 adds grouped Monitor & Window and Server settings. Window preferences are independent of endpoint validation and stored locally in window.json. By default startup is a normal window; the last monitor takes precedence over the leftmost Full HD fallback. Optional primary monitor, maximized, borderless fullscreen and last-mode startup are available. Normal geometry is restored within the current monitor bounds. Preferences apply at next startup; Escape exits fullscreen. Patient sex symbols are softly rendered gray watermarks behind the cell content, with an explicit text tooltip. No additional dependencies.

Version 0.1.11 fills the table's usable width using the native scrollbar allocation rather than a fixed reserve. The final visible column absorbs spare space if all weighted columns have custom widths, without changing saved preferences. The German time header is now Zeit; its default minimum is reduced and the status column receives more room. Worklist titles and sidebar list names show live bracketed result counts based on applied filters and the saved list definitions respectively, including favorites and demo lists.

Version 0.1.12 eliminates the native table's trailing stripe overhang using gapless cell geometry while preserving horizontal scrolling, selection and saved widths. Vertical scrollbar allocation is conditional on actual row overflow. The three neutral gray patient watermarks use rounded reference silhouettes. The project documentation and connection indicator use vendor-neutral DICOM terminology.

Version 0.1.13 draws each internal column boundary as one continuous viewport-clipped line from the header through the worklist body, including row gaps and unused visible table space. Patient sex watermarks use cached single-opacity antialiased masks with smaller rings and longer, clearly separated arrow/cross arms. Existing table widths, scrolling, preferences, row styling and status colors are retained.

Version 0.1.14 makes the worklist table height follow the number of matching result rows up to the available viewport height. Continuous column dividers end at the last visible result row, not the bottom of the window. Both scroll directions remain available when needed; the footer remains anchored. Empty results show the header and the existing no-match message.

Version 0.1.15 groups matching studies by synthetic patient identity, with continuous blue patient bands, individual and tri-state group selection, expandable studies and compact native hover tooltips. Dates use the system's preferred regional locale (German/UK English fallback). The tooltip measures actual rendered text, with 8-point column gaps and matching status styling. Result counts refer to studies; the footer also shows patients. Groups start expanded. No clinical data support.

Version 0.1.16 removes alternating study row shading in both themes. Only patient bands use the group background; selected studies retain selection feedback. The collapsed-patient tooltip is triggered by hovering anywhere on the visible patient band for 500 ms, independently of cell widget IDs. It retains its measured width and status styling.

Version 0.1.17 explicitly left-aligns study descriptions in collapsed-patient tooltips. Short and wrapped descriptions share the same starting position while preserving measured tooltip width and status-column spacing.

Version 0.1.18 uses a compact patient/study hierarchy: shared name column, indented study selection and study icon, inline patient demographics/ID, combined regional study date and time, and synthetic series/instance counters. Status and collapsed-patient tooltip are retained. The old 11-column layout resets to the new nine-column layout on upgrade; saved filters, groups and theme/language preferences are preserved. New column preferences remain adjustable.

Version 0.1.19 uses the same theme-specific blue for patient sex symbols as for the study glyph and expand/collapse arrow. The existing symbol shape, size and antialiased mask remain unchanged.

Version 0.1.20: the Worklists plus button opens a modal to create a named worklist in an existing group or create a group and worklist together. Optional descriptions, favorite flag, copied/editable current search criteria and free text are supported. Cancel does not change the active search or persisted library. The fixed demo-list section remains separate. Existing filters without descriptions remain compatible.

Version 0.1.21 puts New search at the top of the sidebar and collapsible Favorites directly below it. The redundant Worklist and All studies shortcuts are removed (an unfiltered new search still returns all demo studies). Hover a saved worklist for 500 ms or right-click it to access favorite, edit, duplicate and delete actions; no worklist menu on study rows. Favorite changes are saved locally, and the header star is a quick toggle for an active saved list. Delete requires confirmation and only removes the definition. Objects replaces Series / instances as the column heading; badge counts and tooltip remain unchanged.

Version 0.1.22 provides native vector favorite stars, collapsible favorite groups mirroring saved worklists, and a configurable responsive search form. Search-field visibility and order are stored locally. The advanced editor remains available. Archive choices RAD Archiv and Demo Archiv, issuer, source AET and Study UID are synthetic metadata; no live archive lookup. Date calendar and today/yesterday presets are available; ISO, dotted German and US slash input supported. The quick form edits the first matching criterion while advanced mode supports repeated criteria and custom operators.

Version 0.1.23 removes favorite-list counts from the Favorites heading and its group headings. Individual worklists continue to display matching study counts, including in Favorites.

Version 0.1.24 is a fresh build of v0.1.23 after a reported Windows launch failure and an unsuccessful tag workflow startup. No application behavior or settings changes. Windows runtime validation remains pending.

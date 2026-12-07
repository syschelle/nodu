# Testing

## v0.1.24 fresh Windows build

Repeat workspace tests, Clippy, CodeQL, Windows release compilation and executable checksum generation. Manual acceptance pending: extract the new artifact, start nodu on Windows 11, verify the main window opens and existing worklists/preferences are retained. The cause of the reported v0.1.23 launch failure is not established; compilation alone does not establish launch success. No application code changes.

## v0.1.23 favorite headings

Manual acceptance pending: the Favorites heading and every favorite group name have no numeric suffix, in both languages and themes. Individual favorite and regular worklist labels retain their matching study counts, including zero. Add/remove a favorite and confirm empty groups remain hidden. Existing result-count regression tests remain applicable. CI and CodeQL pending.

## v0.1.22 grouped favorites and configurable search

Regression coverage: combined name/PID, synthetic issuer/UID/AET/archive/status filters, date normalization, search-field deduplication and persistence, legacy configuration defaults. Manual acceptance pending: vector stars in header, sidebar and menu in both themes; favorite group expansion and count; responsive 1/2/3-column form, calendar and dropdowns, hidden criteria indicator, advanced mode, field visibility/reordering and cancellation, restart persistence and unchanged worklist table. Dates and archive metadata synthetic only. CI and CodeQL pending.

## v0.1.21 favorites and worklist management

Tests cover persistent favorite toggles without losing unsaved criteria or selected studies, duplicate/edit/move/delete behavior, active index adjustment, and failure atomicity. Manual acceptance pending: New search above collapsible Favorites, no Worklist/All studies shortcuts, hover/right-click menus only on saved sidebar lists, move pointer into popup and leave, click favorite/remove from either section or title star, edit/duplicate/delete with confirmation and cancel, restart persistence, Objects column and unchanged badge tooltip, both languages/themes. CI and CodeQL pending.

## v0.1.20 new worklist dialog

Tests cover existing/new group creation, duplicate names, required fields, atomic failure, cancel semantics (dialog copy), persistence round-trip, favorite/description and legacy filters. Manual acceptance pending: click Worklists +, inspect existing groups, create in Radiologie, create a new group and worklist together, edit/remove/add criteria and AND/OR/free text, verify count and favorite, cancel/close/Escape, duplicate validation and restart persistence in both themes and languages. The predefined demo section remains separate. CI and CodeQL pending.

## v0.1.19 patient icon color

Manual visual acceptance pending: compare patient sex symbols with the study glyph and expand/collapse arrow in both Dark and Light Mode. All use the same theme hyperlink color; existing symbol mask geometry tests remain unchanged. No other layout or behavior changes. CI and CodeQL pending.

## v0.1.18 compact hierarchy

Regression coverage: synthetic series/instance counts, chronological combined date/time sorting, numeric count sorting, compact row height, old 11-column layout migration preserving filters and theme, new nine-column resizing/reordering and FullHD sizing. Manual Windows acceptance pending: check patient demographics and ID inline, child description and checkbox indentation, uniform study background, full blue patient bands, series/instance badges, status column, tooltip, both themes, FullHD at 100%/125%, column customization and scrolling. CI/CodeQL pending. All counters and patients are synthetic.

## v0.1.17 tooltip description alignment

A headless egui layout regression test checks that short and wrapped descriptions start at the same left edge and reserve the same measured column width, with an 8-point gap before the next column. Existing tooltip-width and hover tests remain. Manual Windows acceptance pending: collapse TEST-04 in CT today and verify that both the short and long descriptions begin at the same x-position; status text, tooltip size, hover behavior, regional dates, and theme colors remain unchanged. CI and CodeQL pending.

## v0.1.16 study backgrounds and patient hover

Regression test covers 500 ms hover delay, popup retention area and singular/plural study labels. Manual acceptance pending: all unselected study rows have identical dark/light background, even in a multi-study patient; patient blue bands unchanged; selection still visible. Collapse TEST-04 and hover the name, ID, count or empty blue area without moving for 500 ms; compact tooltip must appear, include both matching CT studies, measured description width and status text, then disappear outside the row and popup. Expanded patients must never show the study tooltip. Check filter changes, viewport clipping, horizontal and vertical scrolling, both themes, and long-description wrapping. CI/CodeQL and Windows visual validation pending.

## v0.1.15 grouped worklist

Regression coverage: unique study keys, grouping and filter scope, partial/all group selection, collapsed visible-row count, regional dates and measured tooltip width limits. Manual Windows/macOS acceptance pending: expand/collapse, full-width blue group bands without grid lines, ID only on parent, checkbox tri-state, no duplicate study description, status colors in tooltip and grid, long description grows tooltip until window limit then wraps, short description shrinks it, eight-row compact scroll area, dates in system preferred locale, both themes, resize/reorder and horizontal/vertical scrolling. Groups start expanded. Synthetic data only. CI and CodeQL pending.

## v0.1.14 content-sized worklist height

Tests cover zero, one, six and large result sets, inter-row spacing, viewport limits and divider endpoints. Manual Windows acceptance pending: switch among lists with 0, 1, 2, 6 and 12 results; the frame and continuous column dividers must stop at the result rows, with no empty grid below. The empty result message remains visible. Resize the window and widen columns to trigger horizontal scrolling; verify shorter lists still shrink vertically and long lists remain vertically scrollable with a fixed header. Check both themes, 100%/125% DPI and anchored footer. Existing column order, widths, watermark geometry and row heights must remain unchanged. CI and CodeQL pending; synthetic data only.

## v0.1.13 continuous column grid and proportional symbols

Tests cover continuous viewport-clipped separator segments, off-screen boundaries, symbol ring centers, attachment geometry and alpha-mask transparency. Manual Windows acceptance pending: compare all three watermarks with the approved reference at 100% and 125% DPI, both themes, selected/striped rows, and minimum patient width. Check rounded arms without bright overlapping junctions, low contrast behind text and unchanged tooltip. Verify continuous dividers from the header to the bottom of the visible table, including empty space and row gaps, no trailing column artifact, scrolling in both axes, live resize/reorder and saved layouts. CI and CodeQL pending; synthetic data only.

## v0.1.12 table edge and neutral terminology

Regression coverage checks that gapless cells retain the original table extent and horizontal overflow behavior after reordering. Manual Windows acceptance pending: inspect the final column with striped and selected rows, short and long lists, horizontal scrolling to both ends, narrow and Full HD windows, live resize/reorder, both themes, and 100%/125% DPI. Ensure no trailing stripe slivers or duplicate divider, and that off-screen columns remain accessible. Compare the three watermark silhouettes against the reference: male arrow, female cross, diverse right arrow and upper-left transverse bar; neutral gray, no badge, behind text. Verify the localized tooltip and disconnected DICOM indicator. Review all current tracked text for vendor-specific references; historical tags/releases are unchanged. CI and CodeQL pending.

## v0.1.11 full-width worklist and bracketed counts

Regression tests cover native width allocation with and without a reserved scrollbar, narrower time column, filling the rightmost column without changing persisted widths, overflow at small sizes, and consistent counts for applied filters, pending edits, empty results and demo scope. Manual Windows acceptance pending: at Full HD and 100%/125% DPI compare the left and right table insets, check continuous header and row stripes up to the usable edge, verify status labels and Zeit header, resize/reorder including all custom widths, check actual scrolling with many rows, and verify bracketed counts in title/sidebar/favorites/demo lists after search and reset. CI and CodeQL pending; synthetic data only.

## v0.1.10 window preferences and patient watermark

Tests cover remembered monitor priority, unique-name match after rearrangement, disconnected fallback, primary preference, geometry clamping, round-trip and malformed-file preservation. Manual Windows acceptance pending: independent monitor settings with unconfigured server endpoints, switch monitors and resize, close and reopen, change display topology and scaling, normal/maximized/borderless fullscreen/last mode, Escape fullscreen, cancel/reset/apply, both themes, readable gray watermark behind patient cell with unchanged text and accessible tooltip. Check server settings remain intact. CI, CodeQL and physical monitor validation pending.

## v0.1.9 startup monitor selection

Unit tests cover unordered monitor enumeration, negative desktop coordinates, exact physical Full HD matching, portrait and higher-resolution exclusion, same-X tie breaking, primary fallback, leftmost fallback, invalid/empty monitor lists, and centered placement of a window that may exceed monitor dimensions. Manual acceptance pending: Windows 11 with multiple Full HD displays (primary in the middle or right), a leftmost non-Full-HD monitor, no Full HD monitor, disconnected monitor, mixed 100%/125%/150% DPI, and one monitor. Confirm that nodu opens maximized on the selected monitor, taskbar remains accessible, resolution/scale never change, the window is not off-screen and Full HD default columns fit at supported scaling. macOS placement is best-effort under the native window manager. CI and physical multi-monitor verification pending.

## v0.1.8 flat table header and live column gestures

Regression tests cover baseline-relative resizing, minimum/maximum widths, crossing multiple column centers, reversing the drag, and preserving the original layout during preview. Manual Windows 11 acceptance pending: continuous rectangular gray header across all columns (including checkbox), centered captions, subtle dividers in both themes, no rounded title chips, unchanged patient rows, live resizing and reordering before release, stable sorting after reorder, Escape cancellation, persistence only on release, reset by right-click, Full HD no default horizontal scrollbar, and stable virtualized scrolling. Check 100% and 125% scaling. Dragging outside the visible viewport does not automatically scroll horizontally. CI and visual validation pending; synthetic data only.

## v0.1.7 personal table layout

New tests cover Full HD default width budgeting at 100% and 125% scale, overflow on narrow work areas, fixed custom widths, stable column moves, invalid layout repair and migration/round-trip of older local libraries. Manual Windows acceptance pending: at 1920×1080 and 100%/125% verify all default columns including Status, no horizontal scrollbar, readable two-line patient cells, unchanged light/dark styling, vertical scrolling with fixed headers, header click sorting after reorder, drag header left/right, resize at its right edge, reset via right-click, reopen with saved layout, and selection following the correct patient. Verify a separate OS user has independent preferences and small monitors permit a smaller window. Central authenticated profile sync and actual clinical data remain out of scope. CI pending.

## v0.1.6 compact UI

Tests cover exact applied criteria summaries without a count prefix, empty/free-text-only summaries, and age calculation including birthdays, future dates and leap days. Manual Windows 11 acceptance: check toolbar at minimum and maximized sizes, settings gear and language dropdown, red connection dots with explanatory tooltips, visible gold favorite star, 12-point blue sex symbols with heavy strokes and no backgrounds, date/age for synthetic female/male/diverse examples, both themes, row selection and padded footer at the minimum window height and high DPI. The demo age reference is 2026-12-04. CI and visual validation pending. Actual network connections and clinical use remain out of scope.

## v0.1.5 responsive worklist

New tests cover summaries of active criteria (empty criteria excluded, localized dates, AND/OR and free text), automatic collapse for saved worklists, and proportional distribution of spare column width with minimum widths preserved. CI and manual visual verification pending. On Windows 11 check 1366x768, 1920x1080 and 3840x2160 at typical OS scaling (100%, 125%, 150%, 200% as applicable). Resize/maximize, collapse the sidebar, toggle search criteria and themes. Confirm that the table uses the available width/height, its header stays visible while scrolling, text is readable without forced wrapping, all columns remain available by horizontal scrolling when narrow, and the footer stays visible. Check selection, sorting, empty results, pending criteria vs applied summary, filter persistence, and compatibility with v0.1.4 settings. No live queries or clinical validation.

## v0.1.4 worklist prototype

Added unit tests for synthetic criteria evaluation (AND/OR/free text), local filter library round-trip and protection of a malformed worklist file against overwrite. Initial PR CI #31: all nine unit tests passed on Windows, Linux and macOS; Clippy failed on three ambiguous assignment formats and two deprecated egui Id::new calls. Both issues have been corrected without relaxing -D warnings. Corrected CI and Windows visual/manual verification pending. On Windows 11, check near-black dark/light themes, DE/EN, sidebar collapse, independent group expansion, list selection, count badges, filter criteria and empty criteria, sorting, row selection, new groups and favorites, restart persistence, and opening/saving the original server settings. Verify a v0.1.3 settings.json is retained and a corrupt worklists.json is reported without replacing it. The fixed synthetic demo date is 2026-12-04; CT today returns six studies. All connectivity indicators are offline, all statuses are synthetic. Do not enter real patient information. Group rename/move/delete, drag-and-drop ordering, virtualized tables, real DICOM queries and roaming profiles remain pending.

## v0.1.3 Windows GUI subsystem

A Windows 11 user screenshot confirms that v0.1.2 starts with an additional console window. v0.1.3 selects the GUI subsystem for Windows release builds, retaining console diagnostics in local debug builds. Windows CI verifies PE subsystem 2 before artifact upload. CI and manual launch retest pending. Extract and double-click the new executable from Explorer; verify only the nodu window appears, both themes still work, and closing nodu exits the process. A successful PE check alone is not a manual launch test.

## v0.1.2 theme correction

Windows 11 user smoke test of v0.1.1 confirmed that the executable launches and accepts a DIMSE FQDN with an explicit port. Light mode changed controls and text but left the content background black. v0.1.2 uses a full-size themed CentralPanel and requests repaint on theme changes. CI and visual retest pending. Verify both themes, repeated switching, resize/maximize, and startup with saved theme; the entire content area must follow the selected theme. Do not treat compilation alone as visual validation.

## v0.1.1 development prototype

Core tests cover endpoint acceptance/default ports, invalid endpoints, Calling AET, polling and default modes. New configuration tests cover persistence, replacement, malformed JSON and rejection of invalid input without overwriting existing valid data.

CI runs workspace tests and Clippy on Linux, Windows and macOS, followed by a Windows x64 release build and SHA-256 artifact generation. Compilation and test results are **pending** until CI reports success. Cargo.lock must be generated and committed before reproducible release builds can be claimed.

Manual acceptance on Windows 11: launch nodu.exe, verify version and warning, switch DE/EN and dark/light, enter valid and invalid endpoints (including IPv6), save/restart, discard changes and verify that no network connections are initiated. Test invalid saved configuration and explicit replacement. Apple Silicon, GPU fallback, multi-monitor, DICOM, Keycloak, installation, security and regulatory validation remain pending.

Use synthetic or properly de-identified data only.

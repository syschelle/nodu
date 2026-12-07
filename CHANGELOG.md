# Changelog

## 0.1.24 – fresh Windows build (unreleased)

- Rebuild the v0.1.23 application under a new version and release tag.
- No UI, feature, configuration or dependency changes.
- Windows launch verification pending; no confirmed runtime fix.


## 0.1.23 – favorite result counts (unreleased)

- Remove favorite-list counts from Favorites and favorite group headings.
- Keep matching study counts on individual worklists, including favorites.

CI and visual validation pending.

## 0.1.22 – grouped favorites and configurable search form (unreleased)

- Replace unsupported star glyphs with native vector icons.
- Mirror original group names in collapsible favorite groups, omitting empty groups.
- Add responsive configurable search form with calendar controls, neutral synthetic archive choices and metadata filters.
- Save visible fields and their order; retain advanced AND/OR criteria and existing filters.
- Add search and persistence regression tests.

CI and visual validation pending.

## 0.1.21 – favorites and worklist management (unreleased)

- Move New search to the top, then collapsible Favorites; remove redundant Worklist and All studies navigation entries.
- Hover/right-click saved sidebar worklists for favorite toggle, edit, duplicate and delete; deletion requires confirmation. Header star toggles the active saved list.
- Persist favorite and list changes atomically; preserve current draft and selection when toggling favorites.
- Rename Series / instances to Objects; keep counts and explanatory tooltip.
- Add worklist management and persistence regression tests.

CI and visual validation pending.

## 0.1.20 – new worklist dialog (unreleased)

- Worklists plus button opens a modal for new worklists instead of creating an empty group.
- Choose an existing group or create a new group together with the worklist; validate required and duplicate names.
- Optional description, favorite, editable copied search criteria, AND/OR and free-text query.
- Save atomically and open the new worklist; cancel leaves current state unchanged.
- Preserve legacy filter files and keep fixed demo lists separate.

CI and visual validation pending.

## 0.1.19 – matching patient icon color (unreleased)

- Use the same theme-specific blue for patient sex symbols, study glyphs and expand/collapse arrows.
- Preserve symbol geometry, size, position and antialiased mask.

CI and visual validation pending.

## 0.1.18 – compact hierarchical worklist (unreleased)

- Shared patient/study name column, single-line patient demographics, inline patient ID and study count.
- Indented child selection, study icon, combined regional study date/time and synthetic series/instance badges.
- Preserve status, patient colors, uniform study rows, selection behavior and hover tooltip.
- Migrate obsolete 11-column layouts to the new default without discarding filters or preferences; new columns remain reorderable/resizable.
- Add count, sorting and migration regression coverage.

CI and visual validation pending.

## 0.1.17 – left-aligned tooltip descriptions (unreleased)

- Fix centered study descriptions in the collapsed-patient tooltip using an explicitly left-aligned layout cell.
- Preserve the measured column width, compact 8-point gap and existing status placement, colors, date formatting and hover behavior.
- Add a headless layout regression test for short and wrapped descriptions.

CI and visual validation pending.

## 0.1.16 – uniform study backgrounds and reliable patient tooltip (unreleased)

- Disable alternating and passive hover shading of study rows; keep patient bands and selected-study feedback.
- Trigger collapsed-patient tooltip using the visible full-width row rectangle and explicit 500 ms dwell, not the combined cell response.
- Schedule a repaint when the pointer is stationary; retain the tooltip while hovering its popup area and clear on filter changes.
- Preserve measured tooltip column widths, compact gaps, localized dates and colored status text.
- Correct singular study count labels in both languages; add hover timing and retention tests.

CI and visual validation pending.

## 0.1.15 – grouped patient worklist (unreleased)

- Group matching studies under a single patient row with independent study selection and tri-state patient selection.
- Blue full-width patient bands without column lines; study rows retain the grid and omit duplicated patient demographics.
- Expand/collapse patients; compact native tooltip with date, time, study description and matching colored text status. Measure rendered text with 8-point spacing and cap to the available viewport.
- Format dates using preferred system locale; preserve ISO keys for filtering and sorting.
- Recalculate table height from displayed rows and retain saved column preferences.
- Add synthetic multi-study patient, regression tests and locale dependencies.

CI and visual validation pending.

## 0.1.14 – content-sized worklist height (unreleased)

- Size the worklist frame to the actual result rows, limited by available window height.
- End continuous vertical column dividers at the last visible result row; no unused grid below short lists.
- Preserve horizontal and vertical scrolling when needed, the fixed header and anchored footer.
- Add result-height and divider-endpoint regression tests.

CI and Windows visual validation pending. Synthetic data only.

## 0.1.13 – continuous column grid and proportional patient symbols (unreleased)

- Draw one continuous divider per internal column boundary, clipped to the visible table viewport.
- Keep horizontal and vertical scrolling, live column gestures and saved widths.
- Use cached antialiased single-opacity masks with smaller rings and longer arrow/cross arms for patient watermarks.
- Avoid overlapping translucent strokes and preserve neutral gray styling in both themes.
- Add geometry and mask regression tests.

CI and Windows visual validation pending. Synthetic data only.

## 0.1.12 – table edge cleanup and neutral DICOM terminology (unreleased)

- Remove trailing row-background overhang and redundant final divider while retaining horizontal scrolling and personal column widths.
- Reserve vertical scrollbar space only when needed.
- Draw gray patient sex watermarks with rounded endpoints and corrected reference silhouettes.
- Use vendor-neutral DICOM terminology throughout current documentation and client.
- Add a table extent and overflow regression test.

CI and Windows visual validation pending. Synthetic data only.

## 0.1.11 – full-width table and bracketed result counts (unreleased)

- Replace the fixed table width reserve with actual native scrollbar allocation.
- Fill unused width with the rightmost column when weighted columns cannot expand, retaining saved preferences.
- Shorten German time caption to Zeit, reduce its default minimum, and allocate more space for status.
- Show bracketed result counts in the worklist title, saved lists, favorites, all studies and demo lists.
- Share the applied-filter selection logic between the title count and the table; add regression tests.

CI and Windows visual validation pending. Synthetic data only.

## 0.1.10 – remembered window placement and patient watermarks (unreleased)

- Group settings into Monitor & Window and Server configuration.
- Remember last monitor and normal window geometry locally; configure startup monitor and normal/maximized/borderless fullscreen/last window mode.
- Default to a normal window; keep leftmost Full HD fallback and avoid changes to display mode.
- Replace small blue sex symbols with softened, low-contrast gray watermarks behind patient text in both themes; retain explicit tooltip.
- Preserve server settings and worklist data, add regression tests.

CI and Windows multi-monitor visual validation pending.

## 0.1.9 – Full HD startup monitor selection (unreleased)

- Prefer the leftmost connected monitor with an active physical resolution of exactly 1920×1080.
- Fall back to the primary monitor, then the leftmost valid monitor if necessary.
- Position the native window using physical desktop coordinates before maximizing; preserve OS taskbar and display settings.
- Add monitor-selection and placement tests without new dependencies.

CI and multi-monitor visual validation pending. Synthetic data only.

## 0.1.8 – flat table header and live column gestures (unreleased)

- Use a continuous square-corner gray header with centered captions and subtle column dividers in both themes.
- Preview column resizing and reordering live in the header and body, relative to the gesture baseline.
- Save the final layout on release; Escape cancels without writing preferences.
- Preserve existing UI, responsive sizing, sort behavior, and personal column configuration.
- Add regression tests for resize clamping and reversible column movements.

CI and Windows visual validation pending. Synthetic data only.

## 0.1.7 – personal worklist columns (unreleased)

- Request a 1920×1080 normal window and start maximized, respecting the OS work area.
- Keep the existing native virtualized table, colors, buttons, and row stripes.
- Fit default columns to available Full HD width and create horizontal scrolling only on overflow.
- Drag headers to reorder data columns; resize from the right edge; reset via header context menu.
- Store column order and widths per OS user with backwards-compatible defaults.
- Prevent clipping the small birth date, age, and sex icon line.
- Add sizing, reorder, migration and persistence tests.

CI and Windows visual validation pending. Synthetic data only.

## 0.1.6 – compact toolbar and patient details (unreleased)

- Remove redundant PACS subtitle and align compact controls to the right.
- Draw settings gear, favorite star, connection dots and sex icons without depending on font glyphs.
- Show a language dropdown and color-only service state indicators with tooltips.
- Remove active-criteria count prefix; retain applied filter values.
- Show patient age and small heavy-stroke blue sex symbols without backgrounds.
- Reserve a padded bottom panel for study counts and refresh controls.
- Add date/age and summary regression tests.

CI and Windows visual verification pending; synthetic data only.

## 0.1.5 – responsive worklist and improved contrast (unreleased)

- Stronger light-mode text, borders, row stripes and blue action accents; larger logical font sizes in both themes.
- Native egui_extras table with adaptive column widths, sticky header, compact virtualized rows, select-all and horizontal scrolling on narrow windows.
- Search editor collapsed by default for saved worklists, with localized applied-filter summary, explicit unapplied-change indicator and bounded expanded editor.
- Full-width search bar, compact adaptive sidebar and improved use of available vertical space.
- Preserve local settings and saved filter format; add summary and column sizing tests.

CI and Windows visual verification pending. Synthetic data only.

## 0.1.4 – native worklist prototype (unreleased)

- Add compact collapsible sidebar with user-named filter groups and favorites.
- Add editable search criteria, AND/OR, free-text filtering, counts and sortable synthetic study table.
- Persist filter groups and UI preferences locally in a separate worklists.json file.
- Move existing server configuration to a dedicated settings window; preserve settings.json compatibility.
- Refine near-black dark and light theme, retain DE/EN and Windows GUI subsystem.
- Add filtering and persistence tests.

CI and Windows UI verification pending. Synthetic demo data only; no DICOM connections, authentication, or clinical functionality.

## 0.1.3 – Windows GUI subsystem (unreleased)

- Launch the Windows release executable without a separate console window.
- Retain the console for local debug builds.
- Verify the executable's PE GUI subsystem in Windows CI before uploading the artifact.

CI and Windows launch retest pending.

## 0.1.2 – theme background fix (unreleased)

- Paint the complete desktop content area using the active egui theme.
- Restore normal panel margins and request repaint on theme changes.
- Preserve the existing endpoint and settings behavior.

Windows visual retest and CI pending.

## 0.1.1 – native client prototype (unreleased)

- Add native egui/wgpu desktop client and version display.
- Add German/English and dark/light UI preferences.
- Add validated nodu, DIMSE and Keycloak host configuration and local JSON persistence.
- Add explicit non-clinical VIEWING prototype indication.
- Add Windows x64 release-build workflow and SHA-256 artifact.
- Add configuration persistence tests and update documentation.

No clinical functionality, live network connections, MSI, central enrollment or validated renderer fallback yet.

## 0.1.0 – development bootstrap (unreleased)

- Preserve the v1.3 architecture and requirements baseline.
- Introduce the dependency-free Rust core and initial configuration validation.
- Add security and testing documentation and a starter CI workflow.

No clinical functionality or validated platform support yet.

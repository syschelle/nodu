# nodu v0.1.16 – Uniform study backgrounds and patient tooltip

Unsigned development preview; not for clinical use.

- All unselected study rows share the same background in both themes; blue patient bands and explicit selection feedback remain unchanged.
- Restore the collapsed-patient tooltip with full-row hit testing and an explicit 500 ms dwell/repaint deadline.
- Keep the tooltip open over its popup and close it when leaving the row/popup or changing filters.
- Preserve dynamic measured text widths, 8-point spacing, regional dates and matching status text/colors.
- Fix singular study count labels; add hover timing and popup-retention regression coverage.

No new dependencies. CI, CodeQL and manual Windows visual validation pending.

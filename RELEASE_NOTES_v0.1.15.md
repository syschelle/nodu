# nodu v0.1.15 – Grouped patient worklist

Unsigned development preview; not for clinical use.

- Group matching studies under unique synthetic patients; expand or collapse each patient, with no duplicate study details on the patient band.
- Full-width blue patient rows, patient ID at patient level, separate study checkboxes and tri-state patient selection.
- Compact hover tooltip for collapsed patients, with regional date, time, description and the same colored status text as the table. Actual text widths and 8-point gaps determine tooltip width; long content wraps at the viewport limit.
- Region-dependent displayed dates via system preferred locale; ISO sort and filter keys remain unchanged.
- Table height follows visible rows; column preferences and scrolling retained.
- Add multi-study synthetic data and grouping, selection, locale and tooltip-sizing regression tests.

New dependencies: chrono and sys-locale. Groups initially expanded. CI, CodeQL and manual Windows visual validation pending.

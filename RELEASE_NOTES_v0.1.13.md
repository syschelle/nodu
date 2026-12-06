# nodu v0.1.13 – Continuous column grid and proportional patient symbols

Unsigned development preview; not for clinical use.

- Draw continuous vertical column dividers from the header through the visible worklist body, without gaps between rows.
- Clip dividers to the visible table area, preserving horizontal and vertical scrolling, live column gestures and personal layouts.
- Improve the proportions of the three gray patient sex watermarks: smaller rings and longer arrow/cross attachments with antialiased rounded strokes.
- Render each symbol with a single cached alpha mask to avoid bright overlapping endpoints; preserve the subdued theme-adaptive appearance and tooltips.
- Add regression tests for divider geometry and symbol masks.

No new dependencies. CI, CodeQL and manual Windows visual validation pending.

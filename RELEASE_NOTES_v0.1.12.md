# nodu v0.1.12 – Table edge cleanup and neutral DICOM terminology

Unsigned development preview; not for clinical use.

- Remove trailing stripe artifacts and redundant final divider without restricting wider tables or horizontal scrolling.
- Use the available width and reserve vertical scrollbar space only when needed.
- Refine the three neutral gray patient watermarks with rounded strokes and reference silhouettes, without badges.
- Use vendor-neutral DICOM terminology in the client and current documentation.
- Keep existing worklist layout, status colors, filters, counts and personal preferences.
- Add a regression test for table extent and overflow after reordering.

No new dependencies. Historical tags and published releases remain unchanged. CI, CodeQL and Windows visual validation pending.

# nodu v0.1.11 – Full-width worklist and bracketed result counts

Unsigned development preview; not for clinical use.

- Use the available table width with only the native scrollbar allocation reserved, removing the previous fixed right-hand gap.
- Retain personal column widths and order; fill unused width without persisting extra width.
- Rename the German time header to Zeit and reduce its default minimum width; give the status column more room.
- Display result counts in square brackets in the worklist title, saved lists, favorites, all studies and demo lists.
- Use the same applied-filter result set for the table and title count; add width and count regression tests.

No new dependencies. Existing appearance and window preferences retained. CI, CodeQL and Windows visual verification pending.

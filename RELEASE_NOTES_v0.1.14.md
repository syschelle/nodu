# nodu v0.1.14 – Content-sized worklist height

Unsigned development preview; not for clinical use.

- Size the table to the matching result rows, up to the available viewport height.
- End continuous column dividers at the last visible result row, leaving the space below free of grid lines.
- Keep horizontal and vertical scrolling when needed, the fixed header and anchored footer.
- Keep existing patient watermarks, row styling, column preferences and empty-result message.
- Add result-height and divider-endpoint regression tests.

No new dependencies. CI, CodeQL and manual Windows visual validation pending.

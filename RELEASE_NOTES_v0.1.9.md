# nodu v0.1.9 – Full HD startup monitor selection

Unsigned development preview; not for clinical use.

- Select the leftmost monitor running at exactly 1920×1080 physical pixels when available.
- Fall back to the primary monitor or leftmost valid monitor when necessary.
- Move the native window before maximizing, including negative desktop coordinates.
- Keep existing display resolution, scaling, taskbar, worklist and preferences unchanged.
- Add unit tests for selection priorities and placement.

No new dependencies. Restored window starts at 1000×700 logical points. Placement is best-effort and not a diagnostic monitor assignment. CI and physical multi-monitor validation pending.

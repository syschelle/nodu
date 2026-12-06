# nodu v0.1.6 – Compact toolbar and patient details

Unsigned development preview; not for clinical use.

- Compact header with icon-only settings, a language dropdown and color-only connection indicators with tooltips.
- Draw the favorite star and sex icons independently of fonts.
- Patient age and small blue heavy-stroke sex icons without backgrounds; the same action blue is used in both themes.
- Show only the applied criteria in the collapsed summary, without a count prefix.
- Reserve a padded footer below the responsive worklist table.
- Retain existing local configuration and filter groups, Windows GUI subsystem and release workflow.

No new dependencies. Age is calculated at the fixed synthetic demo date. All connections remain disconnected; actual DICOM and Keycloak connectivity is not implemented. CI and manual Windows visual validation pending.

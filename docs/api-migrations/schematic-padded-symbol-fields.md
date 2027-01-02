### Schematic checks measure a padded `Value` where KiCad draws it (patch release)

KiCad trims spaces, tabs and line breaks from both ends of a symbol's saved `Value`,
`Footprint`, `Datasheet` and `Description` before drawing it.
`check_schematic_page_fit` measured the saved text, so a padded `Value` past the frame
could give `fits: true`. It and `preview_block_order` now measure the trimmed text, and
treat a blank one as empty. `Reference` and custom fields are measured as saved.

On a `(power local)` symbol, a visible empty `Value` now gives
`local_power_icon_not_measured`, as one with a text already did, because KiCad draws the
icon either way. Page fit then returns `fits: null` instead of `true`, and
`preview_block_order` is blocked. Hide the `Value` to have such a sheet measured.

The other tools that measure symbol fields use the same text, so for padded fields these
can change: overlaps, layout scores, field positions, template extents, routes and power
symbol directions. A finding quotes the trimmed text. Arguments and
response keys are unchanged.

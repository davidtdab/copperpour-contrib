### `import_svg_logo` no longer opens the files an SVG links to (patch release)

It opened every file that an `<image>` element names, by any path the process can read,
and a link to a named pipe blocked the call. Linked files are now left alone.

Images were never imported, but one whose file was there could affect the rest. An SVG
with a linked image now imports as it always did when that file was missing:

- **Scale.** An SVG without a `viewBox`, and with its width or height missing or a
  percentage, is measured from everything in it. `width_mm` now spans it without the
  linked image.
- **Masks.** A path under a `<mask>` that holds only a linked image is not imported. With
  no other path, the call is refused for having no fillable paths.
- **Patterns.** A path whose only fill is a `<pattern>` that holds only a linked image is
  read as `nonzero`, so a hole wound like its outline is filled.

To keep the earlier result, embed the image in the SVG as a data URL.

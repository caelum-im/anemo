# gpui_platform_apple 0.3.0, patched for Caelum

Upstream: <https://crates.io/crates/gpui_platform_apple> (Apache-2.0). The workspace
uses this copy through `[patch.crates-io]`; it must stay at the version the
other GPUI crates pin.
Every change is in `patches/gpui_platform_apple.patch`, which `scripts/vendor.py` checks and
applies.

The first patch draws emojis with an emoji font that the app brings. A font's
fallbacks are handed to Core Text by their names, and it looks for those among
the system's fonts, not among those of `add_fonts`. Emojis were therefore
always Apple's. `layout_line` in `text_system.rs` now lays emojis out as runs
of their own in the first fallback that the app added and that has colors
(`added_emoji_font` and `with_emoji_runs`). Which parts of a text those are is
decided by `crates/caelum-emoji-runs`, which has the tests. The height of a line
remains that of the text's own fonts. Emojis that the app's font lacks are left
to Core Text, as before.

Drop this patch when upstream finds fallbacks among the fonts that were added,
and prefers them for emojis.

The second patch lets the renderer run from iOS 12 on, where upstream wants
iOS 15 (see also `patches/gpui_platform_ios`):

- `build.rs` compiles the shaders for the version in `IPHONEOS_DEPLOYMENT_TARGET`,
  or iOS 12.
- The GPUs of the iPhone 5s, 6 and 6 Plus, and of the iPads from their time,
  can't start a draw at an instance other than the first. `draw_instances` in
  `metal_renderer.rs` passes that number to the shaders instead, which add it
  (`GlobalInputIndex::FirstInstance`). This is so on macOS too, as the shaders
  are the same.
- Those GPUs also take no texture larger than 8192 pixels (`max_atlas_size` in
  `metal_atlas.rs`).
- The Metal of iOS 12 passes no structure within another from a vertex shader
  to a fragment shader, so what is prepared of a background
  (`PreparedBackground` in `shaders.metal`) goes there field by field.
- `supportsFamily:` came with iOS 13. Every device has one of Apple's own GPUs,
  so it isn't asked there (`is_apple_gpu`).

Drop this patch when Caelum no longer runs on iOS 14 and older.

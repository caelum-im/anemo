# gpui_platform_ios 0.3.0, patched for Caelum

Upstream: <https://crates.io/crates/gpui_platform_ios> (Apache-2.0). The workspace
uses this copy through `[patch.crates-io]`; it must stay at the version the
other GPUI crates pin.
Every change is in `patches/gpui_platform_ios.patch`, which `scripts/vendor.py` checks and
applies.

Upstream runs from iOS 15 on. The patch makes that iOS 12, by asking for the
version before it uses what came later (`available!`):

- iOS 12 has no scenes. There the app delegate makes the window, and passes on
  what the scene delegate does otherwise: that the app came to the front or
  left it, and links to open (`has_scenes` and `platform_without_scenes` in
  `application.rs`). The display link calls the app delegate for lack of a
  scene delegate (`renderFrame:`).
- In `window.rs`, the dark text of the status bar and what tells that the
  system went dark or light are for iOS 13, and scrolling with a trackpad or a
  mouse for iOS 13.4.

Drop this patch when Caelum no longer runs on iOS 14 and older.

Another patch has the return key submit a form. Upstream gives it to text fields
as a new line, which those of a single line leave out. Where the field says that
the key does something else (its `input_action`), it is now a press of Enter
first (`press_return` in `text_input.rs`).

Drop this patch when upstream presses Enter itself.

The example is left out, as its script expects GPUI's own repository.

# gpui-mobile 247d4623, patched for Caelum

Upstream: <https://github.com/itsbalamurali/gpui-mobile> at commit
247d46235e3f5b09db8ef69c216d5ce3b354ce4e (GPL-3.0-or-later OR
AGPL-3.0-or-later OR Apache-2.0; Caelum uses it under Apache-2.0).
Only what Caelum builds is copied: `Cargo.toml`, the licenses and `src/`, less
`src/ios`, `src/components` (the widgets, whose `mod` line is taken out of
`src/lib.rs`) and the packages under `src/packages` other than `clipboard`.
The workspace uses this
copy through `[patch."https://github.com/itsbalamurali/gpui-mobile"]`, so it
must stay at the rev the workspace pins (see the GPUI pins in `Cargo.toml`).

Every change is in `patches/gpui-mobile.patch`, which `scripts/vendor.py` checks and
applies. Besides leaving out `components`, there are four.

## Two-finger pinches

GPUI 0.3.0's touch recognizer follows one contact and recognizes no pinch, so
gpui-mobile makes `PinchEvent`s of two fingers itself (`src/pinch.rs`). It
still sends GPUI their touches too. A picture in Caelum's viewer, which moves
with the point between the fingers, was then also dragged by the first finger,
and jumped into a pan with the finger left at the end. `src/pinch_hold.rs`
keeps a pinch's fingers from GPUI, and the `on_touch` handler in
`AndroidPlatformWindow::on_input` (`src/android/window.rs`) asks it:

- One finger passes through unchanged.
- When a pinch starts, the first finger's GPUI contact is cancelled, so it
  does not turn into a tap, long press or pan.
- Every finger down during the pinch is kept from GPUI until it lifts, also
  after the pinch ended.

Its unit tests are in the same file. This crate is not a workspace member:
`scripts/vendor.py test gpui-mobile` runs them. Drop this patch when upstream
keeps the touches of a pinch to itself, or GPUI's recognizer sends pinches.

## Opening the keyboard again

A field keeps its focus when the user closes the keyboard with Back. A tap on
it then asks for the keyboard through GPUI's `request_virtual_keyboard`, but
gpui-mobile opened it only when a field gained focus, so it stayed closed
until the user went to another field. `AndroidPlatformWindow` now has
`show_soft_keyboard` (`src/android/window.rs`), which opens it unless it shows.

Drop this patch when upstream has `show_soft_keyboard` on Android.

## Launching without a window

An activity that starts behind the lock screen gets no surface until the user
unlocks, and the event loop in `src/android/jni.rs` launched GPUI only once
there was one. A call answered on the lock screen could therefore not begin
where Caelum was not running yet. `launch_without_window()` has the loop
launch GPUI anyway. The `on_init_window` callback then says when a window can
be opened. Nothing changes for apps that do not call it.

Drop this patch when upstream can launch without a surface.

## Fonts for every script

`AndroidPlatform::new` (`src/android/platform.rs`) loaded a fixed list of
files from `/system/fonts`. It has no font for most scripts, and
some of its names are not those that phones have: Arabic is in
`NotoNaskhArabic-Regular.ttf`, and newer versions keep Devanagari in
`NotoSansDevanagari-VF.ttf`. Such text, often in display names, came out as
Inter's "NO GLYPH" boxes. `src/system_fonts.rs` now picks a regular Noto font
for each script from the files that are there, and its unit tests are in the
same file. The fonts are mapped, not read, so they cost little memory until
something is drawn with them.

Drop this patch when upstream loads the system's fonts for all scripts.

The phone's emoji font is the one that Android's own list names (`emoji_font` in
the same file), as phone makers bring theirs. It was loaded only with bitmaps,
which Android 13 and later no longer has; `patches/gpui_renderer_wgpu` draws the
newer format too.

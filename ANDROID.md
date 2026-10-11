# ZCB Live — Android port

Status: **untested**. The code was written without being able to compile it
(no Geode SDK / Android NDK / crates.io access where it was written), so expect
to fix a few compile errors on the first build. See "Things to check" below.

## What changed

* `live/egui_gl_hook`: split into `win.rs` (old WGL backend, untouched) and
  `android.rs` (draws egui on the game's own GL context, takes touches).
* `src/main.cpp` (Android only):
  * `CCDirector::drawScene` hook: draws the UI after the game drew a frame
    (GL state is saved/restored around it because cocos2d caches GL state).
  * `CCTouchDispatcher::touches` hook: touches that start on the menu/button are
    swallowed, everything else reaches the game.
  * The UI is only visible outside of levels/editor, or while a `PauseLayer` /
    `EditorPauseLayer` is open.
* `live/src/android_ui.rs`: the floating ZCB button — faded (~40% opacity)
  while idle, fully opaque while pressed, draggable (position is saved),
  tap = open/close the menu.
* `live/src/bot.rs`: same menu as on PC (egui); on Android the window is kept
  inside the screen and always has a wide scroll bar; no hotkeys/shortcut
  section; no file dialogs ("Select clickpack"/"Open folder" are PC only).
* Data folder: `<Geode save dir>/.zcb` (e.g.
  `/storage/emulated/0/Android/media/com.geode.launcher/save/zeozeozeo.zcblive/.zcb`).
  Put clickpacks in `.zcb/clickpacks` (folders), or use ClickpackDB.
  The process working directory is moved to the save dir on Android so the
  relative `.zcb` paths used by `egui_clickpack_db` work too.
* UI scale: the base scale follows the screen height (450 "points" tall) and the
  "UI Scale" slider multiplies it.

## Building

CI: push to GitHub, run the "Build Geode Mod" workflow; it builds Windows,
Android64 and Android32 and uploads the `.geode` files.

Locally (Linux/macOS, Geode CLI + Android NDK installed):

```sh
rustup toolchain install nightly
rustup target add aarch64-linux-android armv7-linux-androideabi --toolchain nightly
cargo install cargo-ndk

cd live
cargo ndk -t arm64-v8a build --release --features geode   # or -t armeabi-v7a
cd ..
geode build --platform android64                          # or android32
```

## Things to check on the first build

1. `CCTouchDispatcher::touches(CCSet*, CCEvent*, unsigned int)` must exist in the
   bindings for Android 2.2081 (same hook other mods use for touch input).
2. Pause detection (`isGamePaused` in `main.cpp`) looks for `PauseLayer` /
   `EditorPauseLayer` in the scene (and one level below). If the button does not
   show up while paused, the layer lives somewhere else.
3. `egui_clickpack_db` is a git dependency that I could not inspect; if it pulls
   in Windows-only crates (e.g. `rfd`, `windows`) it needs a `cfg` there too.
4. Audio: `kittyaudio` -> `cpal` -> `oboe` is compiled for Android (needs the NDK
   C++ runtime). If it gives trouble, enable "Use FMOD" in the Audio tab.
5. FMOD symbols (`FMOD_System_Create`, ...) are resolved against the game's
   `libfmod.so` at load time.
6. Text fields can't be typed into (no soft keyboard bridge yet); sliders and
   drag values work.

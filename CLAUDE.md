# Yodiefast: notes for Claude

Yodiefast is **elijahxwa's personal fork of Spotifast** (github.com/crmne/spotifast),
customized with his own brand, **Yodie Land**. It is not a contribution to
Spotifast.

## Who you're working with

- Elijah is **not a coder**. Explain things simply, in short plain steps, and
  say what he needs to click or type.
- He's on **Windows** (Ryzen 9 7950X, RTX 3090), Spotify Premium, and normally
  runs the official Spotifast install with Soloist playback set to Lossless.
- How he likes to work:
  - Before building something new, show a short step-by-step plan of what it
    will look like and wait for his OK. You may reword his edits to improve them.
  - When something is being made, ask up to 3 quick questions, with an option
    to skip.
  - Before calling a change done, have a **cheaper-model subagent** review it as
    if someone else wrote it, at least two passes, and apply the real fixes.
  - Using several cheaper-model subagents for tedious work is fine, within reason.

## Which upstream rules apply

`AGENTS.md` and `CONTRIBUTING.md` are the upstream maintainer's rules. In this
fork:

- **Keep** the code-quality and architecture rules (views emit `Action`s, no
  blocking work on the UI thread, keep other platforms compiling, prefer
  existing dependencies, don't bypass DRM).
- **Ignore** the parts about issues, pull requests, maintainer approval,
  releases, website, packaging and visual-review evidence. Elijah approves
  changes himself, here.
- Work on `main`, one topic per commit. Mark Yodie Land changes with a
  `Yodie Land:` comment or commit prefix so they're easy to find when merging
  upstream updates later.

## Building on Windows

GitHub builds a portable copy on every push to `main`
(`.github/workflows/yodie-build.yml`, about 13 minutes): Actions tab, newest
green run, **Artifacts > Yodiefast-windows**. The upstream workflows were
removed from this fork.

To build locally instead, install once:

1. **Rust** via rustup (rustup.rs). `rust-toolchain.toml` pins 1.98, and rustup
   fetches it automatically.
2. **Visual Studio 2022 Build Tools** with the "Desktop development with C++"
   workload (MSVC, Windows SDK). It includes CMake.
3. **Ninja** and **LLVM** (for libclang), for example
   `winget install Ninja-build.Ninja LLVM.LLVM`.
4. **vcpkg**, then `vcpkg install glew:x64-windows-static` (MilkDrop needs GLEW).

Then, from an **x64 Native Tools Command Prompt for VS 2022**:

```
set CMAKE_GENERATOR=Ninja
cargo build --release
```

The app is `target\release\spotifast.exe`. Put `packaging\spotifast-portable.txt`
next to it so it runs as a portable copy, with its own `spotifast-data` folder.
On first start it copies settings and sign-in from the installed Spotifast.
Only one copy can run at a time, so quit the installed one first.

For a quicker build without MilkDrop, skip vcpkg and use
`cargo build --release --no-default-features --features soloist-native-audio`.

Check the app actually runs and look at it (screenshots) before telling Elijah
it's done. Say plainly what you could and couldn't test.

## Done so far (Yodie Land changes)

- **Full-screen lyrics** (press F), in `src/ui/lyrics.rs`:
  - The cover is a still circle that pulses gently with the music
    (`cover_pulse`), with a soft ring around it.
  - The title and artist are centred under the cover, followed by a clickable
    progress bar with times (`progress_bar`).
  - The backdrop is a slowly drifting gradient of the cover's colours
    (`gradient_backdrop`, colours evened to one felt brightness). MilkDrop
    still takes over when chosen (V).
- `src/app.rs`: `lyrics_gradient_palette` fetches the cover's colours even
  when "Colour from album art" is off. `check_for_updates` only runs when
  asked by hand.
- `src/ui/widgets.rs`: covers asked to be round are drawn as true circles
  (`paint_circle_texture`, via the `CIRCLE` corner marker). egui corners stop
  at 127.
- `src/updates.rs`: the updater points at this fork, which has no releases,
  so plain Spotifast never replaces it.

The latest build (circle and gradient fixes) hadn't been looked at by Elijah
yet at handoff. **Ask him how it looks first.**

## Next up: the Yodie Land look

He agreed to this direction. Confirm the details with him before building:

1. His **Yodie Land logo** at the top of the sidebar (`yodie/logo.png`: white
   scratchy "YODIE" lettering and a spiderweb with a hanging spider and stars,
   on black).
2. A faint **spiderweb** in corners, with the hanging spider.
3. **Player bar buttons** in pixel-art style matching his Winamp skin: weed
   leaves (previous, play, next), two joints for pause, a lighter for eject,
   and a joint as the seek-bar handle.
4. Small scattered **stars** in the background.

## Other Yodie Land files (`yodie/`)

- `Yodie Land.json`: colour theme (black, white, weed green #78DE4A). Goes in
  Spotifast's themes folder.
- `Yodie Land.wsz`: Winamp 2 mini-player skin. `skin-builder/` holds the
  Python scripts that generated it (`build.py` uses `art.py`; they expect
  Spotifast's built-in skin unzipped at `/tmp/base`).
- `albumcircle.js`: the earlier Spicetify version of the circle-and-lyrics
  screen, for the official Spotify app.
- `logo.png`: his logo. It's his own artwork, OK to use.

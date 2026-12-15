# Regaliant 0.2.2-fork.rc1: fork build with a benchmark

An unofficial build of [Regaliant](https://github.com/SulphurS16/Regaliant) 0.2.2 from the fork
[MeaChrome/Regaliant](https://github.com/MeaChrome/Regaliant). It does **not** come from the
Regaliant author. Please report problems with this build in the fork, not upstream.

This is a release candidate: it has seen less play time than an official release.

## What is different from the official 0.2.2

**A Benchmark page in the launcher.** It plays a fixed route through the game and writes the
result to `user\benchmark\results.txt`. The page prepares what the run needs (a new game save
for the route, a warm-up run so that shaders are ready) and lists the last runs.

Each run's line holds the date, the build, the graphics card, the anti-aliasing as the PC
settings name it (TAA, Off, or the upscaler with its Upscaling mode, and Frame Generation when
it is on), the render size (with the output size while an upscaler fills in above it), the
average frame rate, the 1% and 0.1% lows and the worst frame time. The benchmark uses your own
graphics settings.

![The Benchmark page](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/benchmark-tab.png)

**No brightness jump after the Nexus.** The game keeps one piece of memory under several mip
counts (a luminance pyramid among them). The native renderer held these as separate images, so a
pass could read one that was never written and still held an earlier level's picture: the whole
level grew brighter after leaving the Nexus and stayed so. In this build such a read takes the
image that was written last.

The fix for flickering and stepped edges on RTX 20 and RTX 30 cards that the 0.2.1 fork build
had is in the official 0.2.2 now (Regaliant issue 67), so this build uses the official one.

Everything else is as in the official 0.2.2.

The DLSS and fog fixes of the 0.1.11-fork release candidates were made for the renderer 0.1.10
used. 0.2.0 and later draw the game with a new renderer, so they are not part of this build.
They come back only if the same faults show up again with the new renderer.

## Installation

1. The official **Regaliant 0.2.2** must be installed and working
   ([Releases](https://github.com/SulphurS16/Regaliant/releases)).
   This build holds only the two programs, not the `upscalers` folder.
2. In the Regaliant folder, keep a copy of `regaliant.exe` and `regaliant-launcher.exe`, for
   example by renaming them.
3. Copy the two files from this zip into the Regaliant folder and replace them.

To go back to the official build, copy the saved files back.

## Known issue

In character creation and the in-game menu, the character can flash white or stay white for a
moment once the game uses a lot of video memory (seen above about 18 GB on a 24 GB card). This is
in the official 0.2.2 as well and is reported upstream (Regaliant issue 61).

## Good to know

- This build is made without the profile-guided optimization (PGO) of the official build and
  can be a few percent slower.
- If the launcher offers an update to a newer official version, that update replaces this build.

## Source and license

Regaliant is licensed under the GNU GPL version 3 (`LICENSE`). The source of this build is in
the fork under the tag of the same name. The zip holds no files of the game.

# Regaliant 0.1.11-fork.rc3: fork build with graphics and upscaler fixes and a benchmark

An unofficial build of [Regaliant](https://github.com/SulphurS16/Regaliant) 0.1.10 from the fork
[MeaChrome/Regaliant](https://github.com/MeaChrome/Regaliant). It does **not** come from the
Regaliant author. Please report problems with this build in the fork, not upstream.

This is a release candidate: it works well in our tests, but it has seen less play time than an
official release.

## What is different from the official 0.1.10

1. **Pink fog and rainbow-coloured surfaces are fixed.** The port copied stale data from reused
   video memory into some block-compressed textures (reflection probes). It showed as pink fog and
   noisy rainbow-coloured lit surfaces, for example at the cauldron, at the stained-glass windows
   and in the boss room of 1-1. The check whether the data still belongs to the texture comes from
   [Monumental](https://github.com/v-maxson/Monumental) (commit `cbcbc1a`, GPL v3), which found the
   same bug independently.

   ![Pink fog in 0.1.10](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/pink-fog-0.1.10.jpg)

2. **The flickering tower in the tutorial is fixed (NVIDIA RTX 30 series and older).** One
   tiled lighting shader read values from neighbouring pixels that had skipped part of the work;
   what such a read returns is undefined in Vulkan, and RTX 30 cards returned wrong values at the
   tower's edges. On these cards, that one shader now keeps the pixels together at the few places
   where it reads from neighbours. All other shaders, and RTX 40 and RTX 50 cards, are unchanged.
   (rc1 switched all shaders of RTX 30 cards to slower translation modes, which cost about 5% of
   the frame rate; this fix costs about 1%.) The remaining fine shimmer on horizontal edges, for
   example on the castle walls of Boletaria, is the game's temporal anti-aliasing and looks the
   same in the official build.

   ![Tower flicker in 0.1.10 on an RTX 30 series card (watch the edges while the camera moves)](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/tower-flicker-0.1.10.gif)

   ![The tutorial tower with the fix, same camera movement](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/tower-fixed.gif)

3. **One-frame shadow flashes are fixed.** In the tunnel at the start of 1-1 and in the boss room,
   grass, leaves and ivy flashed lit for a single frame several times a minute because their
   shadows were missing. The cause is an optimization that recorded GPU commands past a parallel
   section before its other parts were done (`past_runs`). It is now off by default. In our tests
   the flashes went from 15-29 per 40 seconds to none, and the frame rate was the same or slightly
   higher (55.5 fps against 55.1 fps). `DS_PAST_RUNS=1` turns the old behaviour back on.

   ![Shadow flash in 0.1.10: a normal frame and the next one](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/shadow-flash-0.1.10.jpg)

4. **New: a benchmark in the launcher.** The launcher has a *Benchmark* tab. *Run benchmark*
   lets the game play a fixed route through six levels by itself (the route of Monumental 0.2.0's
   benchmark, so results compare), in a window with your settings and without the frame rate
   limit, and measures frame rate, 1% and 0.1% lows and the longest frame per segment. It makes
   the save the route starts from by itself, and an optional warm-up run (on by default) is not
   counted. Each run adds a line to `user\benchmark\results.txt`, with a detailed report per
   segment beside it; the tab lists the latest runs. A run takes about 7 minutes.

   ![The Benchmark tab](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/benchmark-tab.png)

   On an RTX 3090 (the counted run after a warm-up run, the same PC and settings):

   | Build | FPS | 1% low |
   |---|---|---|
   | Official 0.1.10, built from source the same way (no PGO) | 51.1 | 37.4 |
   | 0.1.11-fork.rc2 / rc3 | 51.0 | 38.3 |
   | 0.1.11-fork.rc1 | 49.0 | 36.9 |

5. **DLSS, FSR and XeSS upscaling fixed.** While an upscaler rendered below the screen's
   resolution (Quality, Balanced, Performance):
   - **DLSS showed its own picture only every other frame or so.** The frames in between were the
     game's own TAA picture, scaled up. Fine detail flickered between the two pictures and fog
     looked flat; DLSS's developer overlay blinked. The cause was a race between the thread that
     records the final composite and the one that plays DLSS's evaluation. Every frame is now
     DLSS's.
   - **Fog and smoke came out as thick, opaque puffs** with hard, speckled edges (for example in
     the prison of 3-1), with every upscaler. The cause was the negative texture level-of-detail
     bias the port added for upscaling: the game's samplers are shared between materials and the
     bias also moves the levels the game picks itself. The bias is now off. If textures look
     soft at Performance, the Sharpness setting sharpens the final picture without that effect.
   - The upscalers now also get the game's TAA reactive mask (where fog and particles are drawn)
     and more jitter phases while upscaling (8 x ratio squared, as NVIDIA and AMD recommend).

Everything else is as in the official 0.1.10.

## Installation

1. The official **Regaliant 0.1.10** must be installed and working
   ([releases](https://github.com/SulphurS16/Regaliant/releases)).
   This build only contains the two programs, not the `upscalers` folder.
2. In the Regaliant folder, back up `regaliant.exe` and `regaliant-launcher.exe`, for example by
   renaming them.
3. Copy the two files from this zip into the Regaliant folder and replace the old ones.
4. With an **RTX 30 series card or older**, the launcher may prepare the shaders again once at
   the first start, because the translation of one shader changed.

To go back to the original, copy the backed-up files back.

## Good to know

- This build is made without the profile-guided optimization (PGO) of the official build and may
  be a few percent slower than the official download. The table above compares builds made the
  same way.
- If the launcher offers an update to a newer official version, that update replaces this build.

## Source code and licence

Regaliant is licensed under the GNU GPL version 3 (`LICENSE`). The source code of this build is in
the fork under the tag of the same name. The zip contains no game files.

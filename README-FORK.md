# Regaliant 0.1.11-fork.rc1: fork build with three graphics fixes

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

2. **The flickering tower in the tutorial is fixed (NVIDIA RTX 30 series and older).** These cards
   now get the more careful shader translation that upstream gave only to RTX 50, AMD and Intel
   cards. RTX 40 and RTX 50 cards are not affected.

   ![Tower flicker in 0.1.10 on an RTX 30 series card (watch the edges while the camera moves)](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/tower-flicker-0.1.10.gif)

   ![The tutorial tower with the fix, same camera movement](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/tower-fixed.gif)

3. **One-frame shadow flashes are fixed.** In the tunnel at the start of 1-1 and in the boss room,
   grass, leaves and ivy flashed lit for a single frame several times a minute because their
   shadows were missing. The cause is an optimization that recorded GPU commands past a parallel
   section before its other parts were done (`past_runs`). It is now off by default. In our tests
   the flashes went from 15-29 per 40 seconds to none, and the frame rate was the same or slightly
   higher (55.5 fps against 55.1 fps). `DS_PAST_RUNS=1` turns the old behaviour back on.

   ![Shadow flash in 0.1.10: a normal frame and the next one](https://raw.githubusercontent.com/MeaChrome/Regaliant/main/docs/screenshots/shadow-flash-0.1.10.jpg)

Everything else is as in the official 0.1.10.

## Installation

1. The official **Regaliant 0.1.10** must be installed and working
   ([releases](https://github.com/SulphurS16/Regaliant/releases)).
   This build only contains the two programs, not the `upscalers` folder.
2. In the Regaliant folder, back up `regaliant.exe` and `regaliant-launcher.exe`, for example by
   renaming them.
3. Copy the two files from this zip into the Regaliant folder and replace the old ones.
4. With an **RTX 30 series card or older**, the launcher prepares the shaders again once at the
   first start, because their translation changed.

To go back to the original, copy the backed-up files back.

## Good to know

- This build is made without the profile-guided optimization (PGO) of the official build and may
  be a few percent slower.
- If the launcher offers an update to a newer official version, that update replaces this build.

## Source code and licence

Regaliant is licensed under the GNU GPL version 3 (`LICENSE`). The source code of this build is in
the fork under the tag of the same name. The zip contains no game files.

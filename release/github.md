Lands of Lore II Recompiled: Lands of Lore II: Guardians of Destiny (Westwood Studios, 1997) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Lands of Lore II**: GOG's release (*Lands of Lore 1 + 2*), or images of the four original CDs with Westwood's patch 1.30, English or German. No game data is included.

## Changes in 0.50-beta

The first public release.

- Hardware acceleration with GOG's version: the game's own 3dfx mode, which GOG's copy can't switch on, drawn on today's graphics cards. No DOSBox and no Glide wrapper.
- Widescreen up to about 2:1, with more of the world at the sides, nothing stretched, and the interface at the screen's edges. The original 4:3 is a choice in the launcher.
- 3D resolutions up to your display's, anti-aliasing, and smooth edges for plants and other sprites.
- 60 frames a second, or 30, with hardware acceleration and without.
- Controller support for playing, the menus and saving, and a *Crouch toggle* for keyboard and controller.
- *Midi* music through a General MIDI sound bank, or as FM music with the game's own instruments. The recorded *Digital* music works as well.
- Runs from GOG's folder, or from the four CD images: the launcher adds patch 1.30, and there is no changing of CDs. GOG's version with CompiWare's German patch runs too.
- Saved games made with GOG's version and with the Windows version load.

**Hardware acceleration is off in a fresh copy of GOG's version.** Switch it on in the game, not in the launcher: *Options*, *Hardware Acceleration*, *Acceleration*: *On*. Widescreen, higher resolutions and anti-aliasing need it.

The full history is in `CHANGELOG.md`.

## Downloads

- `lol2-rust-0.50-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `lol2-rust-0.50-beta-linux-x64.AppImage`: make it executable and start it.
- `lol2-rust-0.50-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, choose the folder that holds `LOLG.DAT`, or one of the four CD images, or drop it onto the window.

## Status

Menus, the map, movies and conversations keep the original's 4:3 picture, and the Windows version of the game isn't supported. If something doesn't work, please open an issue and attach `lol2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/lol2-god-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders. The sound bank for *Midi* music is GeneralUser GS by S. Christian Collins, and the launcher's fonts are Spleen by Frederic Cambus and Unscii by Viznut; their licences are in the downloads.

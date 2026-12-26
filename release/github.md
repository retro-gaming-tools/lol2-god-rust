Lands of Lore II Recompiled: Lands of Lore II: Guardians of Destiny (Westwood Studios, 1997) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Lands of Lore II**: GOG's release (*Lands of Lore 1 + 2*), or images of the four original CDs with Westwood's patch 1.30, English, French or German. No game data is included.

## Changes in 0.51-beta

- The French version is supported: images of the four French CDs with Westwood's French patch 1.30 (`ll2_130f.zip` or `LL2-130F.EXE`), which the launcher adds. Menus, movies and speech are in French.
- *Add patch 1.30* also takes the patch packed as a `.7z`.
- The launcher recognises the language of the CDs and of the patch by itself, and refuses a patch in another language than the game's.
- **Hardware acceleration is on from the first start** with GOG's version, if your graphics card can draw it. Widescreen, higher resolutions and anti-aliasing need it. You change it in the game, not in the launcher: *Options*, *Hardware Acceleration*, *Acceleration*. If you played 0.50-beta, your setting stays as it was.
- With the CD images of two languages in one folder and one CD missing, the launcher names the missing CD instead of taking the other language's.
- Going to another level no longer stops at the old picture for minutes on a slow or busy computer.

Thanks to @willow3100 for asking for the French version in issue #1.

The full history is in `CHANGELOG.md`.

## Downloads

- `lol2-rust-0.51-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `lol2-rust-0.51-beta-linux-x64.AppImage`: make it executable and start it.
- `lol2-rust-0.51-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, choose the folder that holds `LOLG.DAT`, or one of the four CD images, or drop it onto the window.

## Status

Menus, the map, movies and conversations keep the original's 4:3 picture, and the Windows version of the game isn't supported. If something doesn't work, please open an issue and attach `lol2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/lol2-god-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders. The sound bank for *Midi* music is GeneralUser GS by S. Christian Collins, and the launcher's fonts are Spleen by Frederic Cambus and Unscii by Viznut; their licences are in the downloads.

Lands of Lore II Recompiled: Lands of Lore II: Guardians of Destiny (Westwood Studios, 1997) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Lands of Lore II**: GOG's release (*Lands of Lore 1 + 2*), or the four original CDs, as images or unpacked folders, with Westwood's patch 1.30, English, French or German. No game data is included.

## Changes in 0.61-beta

- *Scaling* on the launcher's *Graphics* tab: *Actual size* (1:1) shows the picture in its own size in the middle of the screen, instead of scaling it up to fill the screen. *Fit to screen*, as before, stays the default.
- The original CDs can also be folders you unpacked them into, one for each CD or all four in one. Choose one of them, or the folder above them, in the launcher. Before, only images of the CDs worked.

Thanks to @willow3100 for asking for the unscaled picture in issue #3.

The full history is in `CHANGELOG.md`.

## Downloads

- `lol2-rust-0.61-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `lol2-rust-0.61-beta-linux-x64.AppImage`: make it executable and start it.
- `lol2-rust-0.61-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, choose the folder that holds `LOLG.DAT`, or one of the four CDs as an image or an unpacked folder, or drop it onto the window.

## Status

Menus, the map, movies and conversations keep the original's 4:3 picture, and the Windows version of the game isn't supported. If something doesn't work, please open an issue and attach `lol2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/lol2-god-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders. The sound bank for *Midi* music is GeneralUser GS by S. Christian Collins, and the launcher's fonts are Spleen by Frederic Cambus and Unscii by Viznut; their licences are in the downloads.

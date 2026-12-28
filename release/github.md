Lands of Lore II Recompiled: Lands of Lore II: Guardians of Destiny (Westwood Studios, 1997) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need your own copy of Lands of Lore II**: GOG's release (*Lands of Lore 1 + 2*), or images of the four original CDs with Westwood's patch 1.30, English, French or German. No game data is included.

## Changes in 0.60-beta

- *Mouse and keyboard: Modern* on the launcher's *Advanced* tab: the mouse turns the view, its buttons attack and cast, the wheel changes the spell, and W, A, S and D walk. E picks things up and puts them away, and R puts them down. *Classic*, the original's controls, stays the default. Looking up and down with the mouse can be turned off.
- F12 opens a controls menu in the game, in the look of the game's own menus: switch between *Classic* and *Modern*, looking up and down with the mouse, and *Crouch toggle*, and put each *Modern* control on another key or mouse button.
- An action that has only a mouse button in the game's *Keyboard Settings*, or no key at all, now works with a controller too. It did nothing before, or something else.
- A left click, or A or Y on a controller, skips a sentence while the hourglass shows in a conversation, with *Classic* and *Modern*. Before, only the game's own key for it did, K.
- With an item in your hand, the controller's A puts it on your character or into the bag, X uses it, and Y puts it down. Before, that took the inventory and the pointer.
- Closing the window ends the game properly. Before, the next start said that the game had not been exited correctly, and asked whether to build its swap file again. After a crash it still asks.
- The game no longer ends at the start with "Sound card not set up correctly" when the computer is very slow or busy.
- The README lists all of the game's keys.
- LB and RB on a controller go on from the spell that is chosen in the game, also after F1 to F6 or a choice in the spell book.
- A game saved after *New Game* was chosen in a running game could be refused as an "Invalid saved game", as in the original. Such saves load now, also those made before.
- The hourglass on the loading screen no longer flickers with hardware acceleration.
Thanks to @McKnallski for asking for modern mouse and keyboard controls in issue #2.

The full history is in `CHANGELOG.md`.

## Downloads

- `lol2-rust-0.60-beta-windows-x64.zip`: unzip anywhere and start the program. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `lol2-rust-0.60-beta-linux-x64.AppImage`: make it executable and start it.
- `lol2-rust-0.60-beta-SHA256SUMS.txt`: checksums of these downloads.

In the launcher, choose the folder that holds `LOLG.DAT`, or one of the four CD images, or drop it onto the window.

## Status

Menus, the map, movies and conversations keep the original's 4:3 picture, and the Windows version of the game isn't supported. If something doesn't work, please open an issue and attach `lol2-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify <file> --repo retro-gaming-tools/lol2-god-rust

You can also build the release yourself with `./build.sh`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by the game's rights holders. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders. The sound bank for *Midi* music is GeneralUser GS by S. Christian Collins, and the launcher's fonts are Spleen by Frederic Cambus and Unscii by Viznut; their licences are in the downloads.

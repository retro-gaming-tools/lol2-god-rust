# Changelog

## 0.61-beta (2027-01-01)

- *Scaling* on the launcher's *Graphics* tab: *Actual size* (1:1) shows the picture in its own size in the middle of the screen, instead of scaling it up to fill the screen. *Fit to screen*, as before, stays the default.
- The original CDs can also be folders you unpacked them into, one for each CD or all four in one. Choose one of them, or the folder above them, in the launcher. Before, only images of the CDs worked.

Thanks to willow3100 for asking for the unscaled picture in issue #3.

## 0.60-beta (2026-12-28)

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
Thanks to McKnallski for asking for modern mouse and keyboard controls in issue #2.

## 0.51-beta (2026-12-26)

- The French version is supported: images of the four French CDs with Westwood's French patch 1.30 (`ll2_130f.zip` or `LL2-130F.EXE`), which the launcher adds. Menus, movies and speech are in French.
- *Add patch 1.30* also takes the patch packed as a `.7z`.
- The launcher recognises the language of the CDs and of the patch by itself, and refuses a patch in another language than the game's.
- Hardware acceleration is on from the first start with GOG's version, which comes with it off. The port turns it on once for each game folder, if your graphics card can draw it; after that the game's own option decides. If you played 0.50-beta, your setting stays as it was.
- With the CD images of two languages in one folder and one CD missing, the launcher names the missing CD. It took the other language's CD before, which mixed the two games.
- Going to another level no longer stops at the old picture for minutes on a slow or busy computer.

Thanks to willow3100 for asking for the French version in issue #1.

## 0.50-beta (2026-12-23)

The first public release.

- Lands of Lore II: Guardians of Destiny (Westwood Studios, 1997) as a native Windows and Linux program, translated statically from the original DOS version into Rust, on a runtime built on SDL3. No DOSBox, no Glide wrapper and no compatibility settings.
- Hardware acceleration with GOG's version: the game's own 3dfx mode, which GOG's copy can't switch on, drawn on today's graphics cards. Switch it on in the game: *Options*, *Hardware Acceleration*, *Acceleration*. The game's software picture works too.
- Widescreen at 16:10, 16:9 and up to about 2:1 with hardware acceleration: more of the world at the sides, nothing stretched, and the interface at the screen's edges. The original 4:3 is a choice in the launcher.
- 3D resolutions from the original's 640 x 480 up to your display's, anti-aliasing (2x, 4x, 8x), smooth edges for plants and other sprites, and sharp textures at a distance.
- 60 frames a second, or 30, with hardware acceleration and without. The hero walks and turns equally fast at both.
- Controller support: walking, looking, fighting, magic, the inventory, the map, menus and saving.
- *Crouch toggle*: crouch at one press and stand up at the next, with the keyboard and the controller.
- *Midi* music through a General MIDI sound bank, or as FM music on an emulated Sound Blaster (OPL3) with the game's own instruments. The recorded *Digital* music works as well.
- GOG's version, or images of the four original CDs (English or German) with Westwood's patch 1.30, which the launcher adds. No changing of CDs. GOG's version with CompiWare's German patch runs too.
- Saved games made with GOG's version and with the Windows version load.
- A save's name is typed in your own keyboard layout.
- A window or fullscreen (F11), VSync on or off (F7), anti-aliasing (F9) and a frame counter (F10); the port's hotkeys can be moved on the launcher's *Hotkeys* tab.
- A launcher in the look of the game, usable with the mouse, the keyboard and a controller.

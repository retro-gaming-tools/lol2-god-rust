# Changelog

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

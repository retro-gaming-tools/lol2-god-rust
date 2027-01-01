# Lands of Lore II, recompiled

A native Windows and Linux version of Lands of Lore II, made by translating the game's original DOS programs statically into Rust, on a new runtime built on SDL3. The version is in `VERSION`, and releases are at https://github.com/retro-gaming-tools/lol2-god-rust/releases.

The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**No game data is included.** You need Lands of Lore II: Guardians of Destiny, the GOG release (English, DOS version 1.30) or the four original CDs with patch 1.30 (English, French or German). The program reads the game's files from your copy when it starts, and checks every program file by SHA-256 before it runs.

## Enhancements

- **Hardware acceleration with GOG's version**: the game's own 3dfx mode, which GOG's copy can't switch on, drawn by the port on today's graphics cards. No 3dfx card and no Glide wrapper needed.
- **Widescreen**: at 16:9 you see a third more of the world at the sides than at 4:3, and nothing is stretched. The portrait, bag, equipment and spells are at the screen's right edge, messages at its left. The original's picture is always 4:3, which you can still choose.
- **Higher 3D resolution**: with acceleration on, the 3D view is drawn at your display's size, from the original's 480 lines up to 2880.
- **60 frames a second**, with hardware acceleration and without. The original runs at 20 or 30 unless you find its option.
- **Smooth edges for plants and other sprites**, sharp textures at a distance, and anti-aliasing (MSAA, 2x to 8x).
- **Controller support**: walking, looking, fighting, magic, the inventory, menus and saving ([controls](#controller)). The original has none.
- **Modern mouse and keyboard** as a choice: the mouse turns the view, its buttons attack and cast, and W, A, S and D walk. A [menu in the game](#controls-menu) changes the keys.
- **Native on Windows and Linux** (AppImage): no DOSBox and no compatibility settings.
- **Saved games of the Windows version load**, as do those made with GOG's.
- **No save refused after *New Game***: in the original, a game saved after starting a new one without quitting could later be refused as an "Invalid saved game".
- **Your own keyboard layout for a save's name**: the original types by the game's language, so the English version gives a German keyboard Z for Y.
- **No installation**: point the launcher at GOG's folder, or at the original CDs, as images or unpacked folders. No changing of CDs.

## The launcher

![The launcher](release/launcher.png)

The launcher opens before the game. Your choices are saved in `lol2-rust.settings.ini` beside the program (beside the `.AppImage` file on Linux; see *Files kept* under the *Advanced* tab), and `--play` on the command line skips the launcher.

The settings are on tabs along the top: **Main**, **Graphics**, **Sound**, **Hotkeys** and **Advanced**. Change tab with LB and RB on a controller, Q and E, Page Up and Page Down, Ctrl+Tab, or a click. *Start game* and *Quit* stay at the bottom of every tab, and both keep the settings for the next start.

**Main**

- **Game files** (information only): where your copy of the game is, and after a tick which version was found, or after an exclamation mark what's missing.
- **Choose folder...**: pick GOG's game folder in a dialog, or drop it onto the window.
- **Choose a disc image or game file**: pick any file of the game, such as `LOLG.DAT`, or the image of any of the four CDs ([The original CDs](#the-original-cds)).
- **Add patch 1.30** (only while the chosen game is version 1.06): pick the patch, the zip or the `.exe` in it. You can also drop it onto the window.

**Graphics**

![The graphics tab](release/launcher-graphics.png)

- **Aspect ratio**: the picture's shape with hardware acceleration on. *Auto* (the default) takes your display's. *4:3 (original)* is the original's picture, with bars at the sides of a wider display. *16:10*, *16:9* and *21:9* show more of the world at the sides; *21:9* ends at about 2:1, the widest the game draws.
- **3D resolution**: the size the 3D view is drawn at with hardware acceleration on. *Display* (the default) is the largest picture of the chosen shape that fits your display. The other sizes are that shape's usual ones. At *4:3 (original)* they start with *640 x 480 (original)*, the original's own size.
- **Anti-aliasing**: *Off* (the default), *2x*, *4x* or *8x* samples per pixel, for smoother edges of walls and objects with hardware acceleration on. The same as F9 in the game.
- **Display**: *Window* or *Fullscreen*.
- **Scaling**: *Fit to screen* (the default) shows the picture as large as the window or display allows. *Actual size* (1:1) shows it unscaled, each of its pixels as one pixel of the screen, in the middle with black around it: 1600 x 1200 stays that size on a 2560 x 1440 display. A picture larger than the window or display is made smaller to fit. At *3D resolution* *Display* the picture fills the display either way. Without hardware acceleration the picture is 640 x 480, which is small at *Actual size*.
- **Frame rate**: *60* (the default) or *30* frames a second, with hardware acceleration and without. This row decides alone: the game's own option *Variable Frame Rate* (*Options*, *Video Controls*) has no effect.
- **VSync**: *On* shows each picture at the screen's refresh, so none is torn. The same as F7 in the game.

**Sound**

- **MIDI music**: how *Midi* music sounds. *Soundfont* (the default) plays it through a General MIDI sound bank. *FM (OPL3)* plays the game's own instruments on the sound chip of a Sound Blaster, which the port emulates. It matters only with *Music Type* set to *Midi* in the game (*Options*, *Audio Controls*), as in a fresh copy of GOG's version; *Digital* is recorded music.

**Hotkeys**

- Change the port's own keys: choose a row and press the new key or controller button (B or Escape cancels). Delete, Backspace or X turns a hotkey off, and *Reset to defaults* brings back F7, F9, F10, F11 and F12.

**Advanced**

- **Mouse and keyboard**: *Classic* (the default) is the original's. *Modern* turns the view with the mouse, attacks and casts with its buttons, and walks with W, A, S and D ([the layout](#modern-mouse-and-keyboard)).
- **Mouse look up and down** (only with *Modern*): *On* (the default), or *Off* for a mouse that only turns left and right.
- **Crouch toggle**: *Off* (the default) crouches while the key (C) or X on the controller is held, as in the original. *On* crouches at a press and stands up at the next, with either. Opening the map or a menu stands up, too.
- **Skip launcher next time**: *On* starts the game straight away from then on. `--launcher` on the command line, or Shift held while the port starts, brings the launcher back.
- **Files kept** (Linux only): *Beside program* (the default) or *Home (XDG)*: `~/.config/lol2-rust` for the settings and `~/.local/share/lol2-rust` for the log.

The chosen row is red with a bright rim and has an arrow at its left. The launcher works with the mouse, the keyboard (arrow keys to choose and change, Enter to confirm, Escape to go back or quit) and a controller (d-pad to choose and change, A to confirm, Start to start the game, B to go back or quit, LB and RB to change tab).

In the game, **F11** switches between fullscreen and a window, **F10** shows or hides a frame counter, **F7** turns VSync on and off, **F9** steps the anti-aliasing through Off, 2x, 4x and 8x, and **F12** opens the [controls menu](#controls-menu). The choices are kept. These keys belong to the port: the game never sees them.

### Hardware acceleration

**Hardware acceleration is on from the first start.** GOG's version comes with it off, so the port turns it on in the game's `OPTIONS.INI`, once for each game folder, if your graphics card can draw it. You change it in the game, not in the launcher: *Options*, *Hardware Acceleration*, *Acceleration*. The game stores the choice when you load or save a game or start a new one, and the port leaves it alone from then on.

If you played 0.50-beta, your setting stays as it was.

With it on, the game draws its 3D view, menus and movies through 3dfx's Glide, which the port draws on your graphics card: smooth textures, the launcher's *3D resolution* and *Anti-aliasing*. With it off, the game draws everything itself at its original resolution, with coarser, unfiltered textures, as GOG's version does.

## Supported versions

The game came as a DOS and a Windows program. The port carries the DOS program, version 1.30, which GOG's release uses, and checks it by SHA-256.

| Version | Program | SHA-256 | Where it comes from |
|---|---|---|---|
| GOG release, patch 1.30 (English) | `LOLG.DAT` | `b27a3534…` | GOG's *Lands of Lore 1 + 2*, the folder of the second game |
| CD 1.30 (English, French or German) | `LOLG.DAT` | `9aa18fe5…` | The original four CDs with patch 1.30 |
| CD 1.06 (English, French or German) | `LOLG.DAT` | `102b962d…` | The original four CDs; the launcher adds patch 1.30 |

**In German:** the port also runs GOG's version with the [German Patch V3](https://www.compiware-forum.de/downloads/file/221-lands-of-lore-guardians-of-destiny-german-patch/) from CompiWare, which brings the German texts, voices and movies. It has its own installer and is made for GOG's version. Install it into GOG's folder, then choose that folder in the launcher. The patch isn't part of this port.

The Windows program isn't supported.

### The original CDs

The CDs hold version 1.06, and the port runs 1.30, so you need images of all four CDs and Westwood's patch 1.30: `ll2_130e.zip` for the English game, `ll2_130f.zip` for the French one, `ll2_130g.zip` for the German one.

1. Put the images of all four CDs in one folder (`.iso`, or `.bin` with its `.cue`). Folders you unpacked the CDs into work too, one for each CD or all four in one. All four have to be of the same language: a missing CD isn't filled from another language's set.
2. In the launcher, choose any one of them. It says *Version 1.06: needs patch 1.30*.
3. Choose *Add patch 1.30* and pick the zip, or the `LL2-130E.EXE`, `LL2-130F.EXE` or `LL2-130G.EXE` in it. A `.7z` with the patch works too. The patch has to be in the game's language: the launcher compares its texts with the game's and refuses another language's.

The port unpacks the four CDs into one folder beside the program, `lol2-rust-game`, which takes about 2 GB, and adds the patch there. The images aren't changed. Your saved games are in `SAVEGAME` in that folder.

The patch also goes into a folder with a game at 1.06 that you unpacked yourself. The old program is kept there as `LOLG.DAT.106`.

## Starting

Install the game from GOG, start the port and choose the folder that holds `LOLG.DAT` in the launcher. For the CDs, see [The original CDs](#the-original-cds). The port plays from that folder: its saved games (`SAVEGAME`) and settings (`OPTIONS.INI`) are the ones GOG's version uses, so you can go on with a game you started there.

## What works

- The menus, the intro and the movies.
- Both ways of drawing: with hardware acceleration and without.
- Saving, loading and autosave, and saved games made with GOG's version or the Windows version.
- Sound effects, speech, and the music, recorded (*Digital*) or *Midi* (*Options*, *Audio Controls*, *Music Type*), through a sound bank or as FM music.
- The game's own options for sound, picture, keys and mouse.
- Mouse, keyboard and controller.

### Controller

The original has no controller support. Buttons are named as on an Xbox controller:

| Control | In a level | In menus, movies and the map |
|---|---|---|
| Left stick | Walk and sidestep; a full push runs | The pointer |
| Right stick | Look around, or move the pointer (after R3, or while the inventory or the spell list is open) | The pointer, slowly |
| A | Left click: use, open, pick up, talk. With an item in your hand: put it on or into the bag, or into the slot under the pointer while the inventory is open. While the hourglass shows: skip the sentence | Enter after the D-pad, else a left click. While the hourglass shows: skip the sentence |
| B | Jump; with the pointer on, a right click | Escape: back |
| X | Crouch while held, or on and off with the launcher's *Crouch toggle*. With an item in your hand: use it | Right click |
| Y | Target. With an item in your hand: put it down, or give it to the person in the middle of the view. While the hourglass shows: skip the sentence | Skip the conversation |
| RT / LT | Attack / cast (hold and let go to throw) | Left click / right click |
| LB / RB | Previous / next spell group | The map's layers |
| D-pad | Up spells, down inventory; left bag and right equipment, which open the inventory first | Arrow keys |
| L3 | Always run, on or off | |
| R3 | The pointer, on or off | |
| Start | The game's menu | Escape |
| Back | Tap: the map. Held for a second: quick save | Leaves the map |

In an empty name field for a saved game, A types the next free number, and A again saves.

VSync (**F7** on the keyboard) and anti-aliasing (**F9**) have no button of their own; give them one on the launcher's *Hotkeys* tab.

### Keyboard and mouse

These are the original's keys, as installed. *Options*, *Keyboard Settings* in the game changes those marked with a dot (•), and Ctrl+R there brings them all back. With *Mouse and keyboard* on *Modern*, some differ in a level: see [Modern mouse and keyboard](#modern-mouse-and-keyboard).

**Moving and looking**

| Key | Does |
|---|---|
| Up or keypad 8 / Down or keypad 2 • | Walk forward / back |
| Left or keypad 7 / Right or keypad 9 • | Turn |
| Keypad 4 / 6 • | Sidestep |
| Alt held, with a turn key • | Sidestep instead of turning |
| Shift held • | Run |
| Home • | Always run, on or off |
| Space or D • | Jump |
| C held • | Crouch (on and off with the launcher's *Crouch toggle*) |
| Q / Z • | Look up / down |
| A • | Look straight ahead again |
| U • | *Fix facing*, on or off: walking forward, the view turns by itself towards the way you really move, such as along a wall |
| X held • | Walk with the mouse |
| V or the right button • | Walk with the mouse, on or off |
| L held • | Look around with the mouse |
| . (full stop) • | Look around with the mouse, on or off |

**Fighting and magic**

| Key | Does |
|---|---|
| F • | Attack |
| S • | Cast: hold to charge, let go to throw |
| F1 to F6 • | Choose a group of spells |
| 1 to 5 • | Cast the chosen group's spell of that level |
| M • | Open or close the spell book |
| T • | Target |
| N • | Change the target |

**Things and the inventory**

| Key | Does |
|---|---|
| Left button or P • | Use, open, pick up, put down, talk |
| W • | Use the item in your hand |
| R • | Put the item in your hand away: on the hero if its place is free, else in the bag |
| 6 to 0 • | Use an item from the bag's first five places |
| I • | Open or close the inventory |
| B / O • | In the inventory: open or close the bag / the equipment |
| [ / ] • | In the inventory: scroll the bag down / up |
| G • | In the inventory: switch the gauges between might and experience |

**Conversations and movies**

| Key | Does |
|---|---|
| Left button | Talk to people, look at and take things. While the hourglass shows: skip the sentence |
| K • | Skip the sentence, or the movie |
| Escape | Skip the movie |

**Map, saving and the rest**

| Key | Does |
|---|---|
| Tab | Open the map; Tab, Backspace or Escape close it |
| In the map: arrow keys | Move it |
| In the map: Z, End or keypad + / A, Home or keypad - | Zoom in / out |
| In the map: Page Up / Page Down | Other layers |
| In the map: Insert / Delete | Other areas |
| In the map: C / P | Centre it / back to the hero |
| In the map: the scroll at the left, then a click | Write a note there; Enter keeps it |
| F8 • | Quick save |
| H • | Help |
| - / = • | Make the view smaller / larger |
| Escape | The game's menu; in a menu, back |

**The port's own keys** (changed on the launcher's *Hotkeys* tab)

| Key | Does |
|---|---|
| F7 | VSync, on or off |
| F9 | Anti-aliasing: Off, 2x, 4x, 8x |
| F10 | Frame counter, on or off |
| F11 | Fullscreen or a window |
| F12 | The [controls menu](#controls-menu) |

### Controls menu

**F12** stops the game and opens the port's own menu, at any time. It has the launcher's three rows for the controls (*Mouse and keyboard*, *Mouse look up/down* and *Crouch toggle*) and every key and mouse button of the *Modern* layout. What you change counts at once and is kept for the next start.

- **Move** with the arrow keys, the mouse or a controller's d-pad. Enter, Space, a click or A changes the chosen row. Escape, a right click, B or F12 goes back to the game.
- **Another key**: choose one of the two places of a row, then press the new key or mouse button, or turn the wheel. Escape leaves it as it was. The port's own keys, such as F10, can't be used.
- **A key that has another row** is exchanged with it. If the game itself uses the key, the menu says for what; with *Modern*, your choice wins in a level.
- **A red warning at the top**, "No key left for: Jump", names the game's own commands that can't be reached in a level, because *Modern* uses all of their keys: for example jump, if you put it only on W in the game's menu. The *Modern* keys that cause it are marked red too, and with one of them chosen, the bottom line says which command it takes the key of. Give the command another key in the game's menu, or move the *Modern* control.
- **Delete** empties a place. *Reset the Modern keys* brings back the layout below.

The game's other keys, such as jump, crouch and the inventory, are changed in the game under *Options*, *Keyboard Settings*.

### Modern mouse and keyboard

With *Mouse and keyboard* on *Modern* (the launcher's *Advanced* tab, or F12 in the game), these apply in a level. F12 changes them:

| Control | Does |
|---|---|
| Mouse | Turns the view and looks up and down |
| Left button | Attack |
| Right button | Cast; hold to charge, let go to throw |
| Wheel | Previous / next spell |
| Middle button or V | Frees the pointer, and gives the mouse back to the view |
| W / S | Walk forward / back |
| A / D | Sidestep |
| E | Use, open, pick up, talk, with what's in the middle of the view. With an item in your hand: put it away, on the hero if its place is free, else in the bag |
| F | Use the item in your hand |
| R | Put the item in your hand down, or give it to the person in the middle of the view |
| X | Look straight ahead again |

All other keys stay as in the tables above: **I** opens the inventory, **Space** jumps, **C** crouches, **Shift** runs, **T** targets, **K** skips a sentence. L and . do nothing, as the mouse always looks around. Your own keys in *Options*, *Keyboard Settings* aren't changed, but the keys and buttons in this table do what it says, whatever you set there.

The pointer is free by itself while the inventory or the spell book is open, in rooms, on the map and in menus. The mouse buttons then click as in the original. *Mouse Movement Speed* and *Mouse Look Y-axis* in the game's options count here too.

## Known limits

- Widescreen needs hardware acceleration. Menus, the map, movies and conversations keep the original's width, with black beside them.
- On displays wider than about 2:1, such as 21:9, there are bars at the sides: the game's engine draws no wider view.
- With the controller, these stay on the keyboard: names for saved games other than a number, the bag's quick slots (6 to 0), spell levels (1 to 5), changing the target (N), and the map's zoom, areas and notes.

If something doesn't work, please open an issue and attach `lol2-rust.log`, which is beside the program (beside the `.AppImage` file on Linux, or in `~/.local/share/lol2-rust` with *Files kept* set to *Home (XDG)*). After starting again, it's `lol2-rust-previous.log`.

## Why the source is here

So you don't have to trust a download. Everything that makes the release is in this repository:

- `programs/`: the game's code, translated to Rust by the recompiler, a folder for each program, and `src/`, which starts them. Don't edit them by hand: they're regenerated.
- `mods/`: hand-written Rust that replaces some of the game's functions (see below).
- `runtime/`: the hand-written runtime: the CPU state, the DOS functions the game calls, video, sound and input on SDL3, and the launcher.
- `recompiler/`: the static recompiler that wrote `programs/` and `src/`.
- `build/`, `build.sh`, `regenerate.sh`: the Docker build for the release, and the check that the code matches your game.
- `.github/workflows/build.yml`: GitHub builds the release from a tagged commit, with build provenance.
- `CHANGELOG.md`: what changed in each version, and `changes.sh`, which shows the full diff between two versions.

## Building

You need Docker, and nothing else.

    ./build.sh

This builds an image with pinned tools (Rust, MinGW, SDL3, appimagetool), then the Windows zip and the Linux AppImage, into `dist/`.

## Checking the code against your game

    ./regenerate.sh /path/to/your/game [/another/folder ...]

This builds the recompiler, runs it on your copy of the game with the settings in `recomp.json`, and compares the result with the rest of this repository. The game has a program for each of its versions, and you will have only some of them. The script finds each program by its SHA-256 in the folders you give it, subfolders included (the installed game, an unpacked disc, the files of a patch), checks every one it finds against its folder in `programs/`, and lists the others as not checked. No difference means the code of the programs you have is exactly what the recompiler makes from them.

## Checking a release

Release files built by GitHub carry a provenance attestation. With the GitHub CLI:

    gh attestation verify <file> --repo retro-gaming-tools/lol2-god-rust

It tells you which workflow run and which commit built the file.

## Comparing versions

Each version has a tag `v<version>`, such as `v0.5-beta`.

    ./changes.sh 0.5-beta 0.6-beta > changes.diff

This lists the changelog entries, the commits and the files that changed, then the diff of everything written by hand: the runtime, the mods, the recompiler and the build. The translated code in `programs/` is only summarised, with a line for each program, because a regeneration rewrites much of it. Add `--code` for its full diff.

## Mods

Each `.rs` file in `mods/` is hand-written Rust, and a `pub fn f_XXXXXXXX(cpu: &mut Cpu)` in one replaces the game's function at that address everywhere. The translated original stays callable as `o_XXXXXXXX`. Start a mod file with `use crate::code::*;` and `use recomp_runtime::Cpu;`. A line `//! launcher: LABEL` gives the mod an On/Off row in the launcher (`launcher-off:` for one that starts off, `launcher-advanced:` for one on the advanced page), and its functions then begin with `if !host::mod_enabled(cpu, "FILE") { return o_XXXXXXXX(cpu); }`.

## Licence

The recompiler, the runtime, the mods and the build scripts are under the MIT licence in `LICENSE`.

MIDI music is played by [rustysynth](https://github.com/sinshu/rustysynth) (MIT) with the GeneralUser GS sound bank v2.0.3 by S. Christian Collins (https://www.schristiancollins.com), which is built into the program. Its licence is in `runtime/assets/GeneralUser-GS-LICENSE.txt`.

The launcher's text is drawn in two bitmap fonts that are built into the program: Unscii-16 by Viznut (https://github.com/viznut/unscii, public domain; see `host/assets/Unscii-LICENSE.txt`) and Spleen by Frederic Cambus (https://github.com/fcambus/spleen, BSD 2-Clause; its licence is in `host/assets/Spleen-LICENSE.txt`).

The code in `programs/` is translated from the program files of the original game, including the Watcom C runtime they come with. That code belongs to its rights holders, so no licence is granted for it here. This project isn't affiliated with or endorsed by them. Please buy the game.

Generated for `lol2` by the recompiler in `recompiler/`.

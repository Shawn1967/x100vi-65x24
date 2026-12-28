# What was changed in the X100VI firmware for 65:24

## Summary

The card version is Fuji’s X100VI firmware 1.31 with 383 small edits (1,532 bytes) and two added data blocks (39,952 bytes), out of about 110 MB. This page describes version 2h, December 2026, and the power options added after it.

Fuji’s firmware already knows 65:24 as ratio number 4, but the X100VI does not offer it. Most of the edits fill in tables that Fuji left at zero for that ratio.

- **It runs from the SD card only.** Nothing is installed, and the camera’s own firmware (1.32) is not modified. A normal start uses the internal firmware as before.
- **The camera’s saved settings are shared.** Both versions read and save the same settings, so the card version is built never to leave 65:24 in them.
- **Existing ratios are kept.** 3:2, 16:9, 1:1, 4:3 and 5:4 use the same numbers as before.

## What changed, by feature

| Feature | What the camera does now | How |
| --- | --- | --- |
| Menu | IMAGE SIZE lists 65:24 in L, M and S, with its own badges | Ratio 4 is marked as allowed, and longer copies of four menu lists are added |
| JPEG | L 7728 x 2856, M 5472 x 2024, S 3888 x 1440 | Sizes and quality values are filled in. Three entries for sizes this camera lacks are reused |
| RAW | The file keeps the full 3:2 data and opens cropped in Lightroom | The RAW’s image area is written as the 65:24 area |
| LCD and EVF | Live view is framed at 65:24 | The layout tables are filled in |
| Optical finder | The bright frame shows 65:24 | The frame height is multiplied by 0.5547 for this ratio only |
| Wide adapter | Corner marks sit at the 65:24 height, joined by top and bottom lines | The marks are moved and two thin lines are drawn |
| Start | The camera always opens in 65:24, in the last L, M or S used | The ratio is set just after the saved settings load |
| Saved settings | The internal firmware finds its own ratio, not 65:24 | 65:24 is swapped for the ratio already saved, or for 16:9 if that is not usable. The same applies to C1 to C7 |
| Sleep | The card version does not switch itself off when idle | The sleep timer is told that AUTO POWER OFF is OFF. The setting itself is not changed |
| RAW conversion | 65:24 can be picked in L, M and S when converting a RAW in the camera | The conversion step now recognizes 65:24. Before, it turned any ratio it did not know into 3:2 |

The saved-settings change exists because original 1.31 cannot take a photo if it starts with 65:24 saved. In the simulator it asked for a 0 x 0 JPEG and wrote no file.

## Power options

The card maker has two options. Its defaults make version 2h exactly.

| Option | What it does | How |
| --- | --- | --- |
| Stay awake, on by default | With it off, AUTO POWER OFF works as the camera is set. The camera wakes up in its internal firmware | The one sleep edit is left out |
| Performance mode, the camera’s own setting by default | Starts in BOOST, NORMAL or ECONOMY every time | The mode is set just after the saved settings load, next to the 65:24 ratio. When settings are saved, the mode already in the camera’s memory is put back, so the internal firmware keeps its own. A mode changed in the menu lasts until the camera is switched off |

A chosen performance mode uses five more words in the same routine as the 65:24 start. Its setting is number 0x5fa, stored at 0x26a33f9 after loading.

## Exact edits

Each edit replaces one 4-byte word. Addresses are camera memory addresses for firmware 1.31 only, and they equal offsets in the unpacked firmware image. `card-maker/builder/src/words.rs` lists the new value of every word. `edits/mk.py` works them out and also lists the old ones.

| Group | Edits | Where |
| --- | --- | --- |
| Allow 65:24 in every mode | 7 | 0x170c080 |
| Menu list pointers | 10 | 0x18d6538, 0x18f7af0, 0x190ee28, 0x19621e8, 0x1962220 |
| Menu sizes and the size line under the list | 23 | 0x19b36e0 to 0x19b37c7, 0x5ad9120 to 0x5ad92d3 |
| Badge lookup (four functions rewritten) | 65 | 0x5e96f70 to 0x5e970af |
| Recording, develop and file sizes | 36 | 0x1b79abc onward, 0x1b7b050 onward, 0x1b7ec98 onward, 0x1b7f1f0 onward |
| JPEG encoder sizes and quality | 23 | 0x635d890 to 0x635d8bf, 0x635de0c to 0x635df9f |
| Live view, playback and preview layout | 49 | 0x1b7a8e4, 0x1b7b618, 0x1ba2a54 onward, 0x3600b54 onward, 0x4062724 onward |
| RAW image area | 15 | 0x306cc64 to 0x306cc9f |
| Optical finder frame height | 11 | 0x2f9e400, 0x5e97034 to 0x5e9705b |
| Wide adapter marks | 46 | 0x5ace1e8 to 0x5ace293, 0x5e96fac to 0x5e96fbf |
| Wide adapter lines | 33 | 0x5ace0bc to 0x5ace3d7 |
| Start in 65:24, and keep it out of saved settings | 57 | 0x14ae0cc to 0x14ae1a3, called from 0x156f58c, 0x15721c8 and 0x15725ac |
| No sleep | 1 | 0x2da8448 |
| Ratio in RAW conversion | 7 | 0x63bb400 to 0x63bb41b |

Two data blocks are added in memory that is empty in the original:

| Block | Size | Where |
| --- | --- | --- |
| Menu lists with the 65:24 rows | 10,192 bytes | 0xdbe000 |
| 65:24 badges and their index | 29,760 bytes | 0xdc8000 |

Room for new code came from a routine that nothing calls, branches for sizes and ratios this camera does not offer, repeated code that could be shared, and shorter rewrites of the badge lookup functions.

## What has been tested

Version 2h and everything before it has run on the real X100VI. One camera has been used for all of the tests.

| Item | Simulator | Real camera |
| --- | --- | --- |
| Start from the card, and return to 1.32 on a normal start | Card start itself cannot be simulated | Works |
| 65:24 in the menus, LCD and EVF | Works | Works |
| JPEG, and RAW cropped in Lightroom | Works | Works |
| Optical finder frame | Calculation checked, not seen running | Works |
| Wide adapter marks and lines | Works | Works |
| Optical finder frame with the teleconverter | Not run | Works, matches the photo |
| Normal ratio left behind after switch-off (2f) | Works | Works, came back in 16:9 |
| Always opens in 65:24 (2g) | Works | Works |
| Internal firmware keeps its own ratio (2g) | Works | Works |
| No sleep (2g) | Works with a 2 second timer | Works |
| 65:24 in the camera’s RAW conversion (2g) | Not run | Did not work: the entry was labeled 16:9 and made a 3:2 photo |
| 65:24 in the camera’s RAW conversion (2h) | Works | Works |
| Card starts in the chosen performance mode | Works for all three | Works, tried with ECONOMY |
| The internal firmware’s performance mode is put back when saving | Works, saving routines run on their own | Works, BOOST came back |
| Stay awake turned off | Same as the original code | Not reported yet |

Not tested on the camera: HEIF, and focus points near the edge of the 65:24 frame. Firmware 1.32 could not be examined, because Fuji has no public file for it.

One known cosmetic difference: with the wide adapter on, the top left mark was missing in ratios other than 65:24.

## Versions and files

The card needs two files: `ffboot.bin`, the edited firmware image, and `marble_init.bin`, the loader that starts it. The loader differs from the one on the unmodified card by 8 bytes, which hold the image’s length and checksum.

| Version | What it added |
| --- | --- |
| 1 | Unmodified 1.31, to prove that starting from the card works |
| 2 | 65:24 in menus, live view, JPEG and RAW |
| 2b | Fixed the garbled 65:24 labels |
| 2c | Optical finder frame |
| 2d | Wide adapter corner marks |
| 2e | Lines between the marks |
| 2f | 65:24 is saved as 16:9 |
| 2g | Opens in 65:24, does not sleep, and leaves the internal firmware’s ratio alone |
| 2h | 65:24 works in the camera’s RAW conversion |
| 2i | The card maker’s power options. With the default options, the card files are the same as 2h |

`edits/mk.py` works out the edits from an unpacked copy of Fuji’s 1.31 update file. The card tool from [openfugaku-tools](https://github.com/openfugaku/openfugaku-tools) then makes the two card files.

`restore-full-3x2-raw.html` is a separate helper that removes the 65:24 crop from a RAW file.

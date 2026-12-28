# 65:24 for the Fujifilm X100VI

Adds the XPan 65:24 aspect ratio to the X100VI, with firmware 1.31 started from an SD card. Nothing is
installed on the camera, and it goes back to its own firmware at the next normal start.

65:24 is available in L,M and Small sizes. Framing is available for the rear LCD, EVF and optical view finder. 
65x24 framing also works with the wide angle adapter and the teleconverter. With the wide angle adapter the 
OVF will give you top and bottom framelines for 65x24 and the width is roughly the full width of the finder. 


The Fuji Xpan with 45mm is roughly 72x30 degree FOV.

- X100VI + wide angle adapter in 65x24 is roughly 65x27 degree FOV.
- X100VI no adapter in 65x24 is roughly 54x21 degree FOV.
- X100VI teleconverter in 65x24 is roughly 40x15 degree FOV which exactly matches the XPAN with the 90mm.

**This is unofficial and has been tested on a camera, which has firmware 1.32 installed. Use it
at your own risk.** Fujifilm is not connected with this project.

No Fujifilm firmware is included. You supply your own X100VI 1.31 update file (`FPUPDATE.DAT`), and
every other version is refused.

[![65:24 on the X100VI: quick menu, image size list, electronic finder and optical finder](docs/video/65x24-demo.gif)](docs/video/65x24-demo.mp4)

The preview above shows short parts of the [full video](docs/video/65x24-demo.mp4) (45 seconds, no sound).
The last part has the wide angle adapter on, where lines in the optical finder mark the top and bottom of the
65:24 frame.

## What is here

| Path | What it is |
| --- | --- |
| `card-maker/65x24-card-maker.html` | The web page that turns your 1.31 update file into the two SD card files |
| `card-maker/` (the rest) | The page's source, and how to rebuild it |
| `restore-full-3x2-raw.html` | A page that removes the 65:24 crop from a RAW file, so Lightroom shows the full 3:2 frame |
| `docs/changes.md` | What was changed, where, and what has been tested |
| `docs/video/` | The video of 65:24 on the camera, and its short preview |
| `edits/` | The script that worked out the edits. You only need it to change them |

## Make the card

**Before you start, download version 1.31 of the X100VI update file, `FPUPDATE.DAT`, yourself** from
[Fujifilm's firmware page](https://fujifilm-x.com/en-us/support/download/firmware/cameras/x100vi/). It is not
included here, and the card maker doesn't work without it. You don't need to install it on the camera.

You also need a computer and an SD card formatted as FAT32. Cards of 32 GB or less that were formatted
in the camera normally are.

1. Download `65x24-card-maker.html` from the
   [latest release](https://github.com/Shawn1967/x100vi-65x24/releases/latest).
2. Open the downloaded page in **Google Chrome** on a computer. Safari can't make the files and stops with the
   error "The I/O read operation failed".
3. Pick your power options. The default ones are fine if you aren't sure.
   - **Stay awake** ignores AUTO POWER OFF.
   - **Performance mode** can start the camera in Boost, Normal or Economy, whatever the internal firmware
     is set to.
4. Choose the `FPUPDATE.DAT` file you downloaded from Fujifilm. The file is not uploaded anywhere.
5. Click **Save the card files**, then open the zip file that it saves.
6. Copy `ffboot.bin` and `marble_init.bin` from the zip to the SD card. Put them at the top level, not
   inside a folder. Don't copy `FPUPDATE.DAT` to the card.

## Start the camera in 65:24

1. Turn the camera off and put the SD card in.
2. Press in the front and rear command dials and hold them while you turn the camera on.

The camera opens in 65:24. With **Stay awake** on, it ignores AUTO POWER OFF while it runs from the card. Auto Power off is 
disabled on the **SD card boot** due to the camera waking from internal firmware.

To go back to the internal firmware, just turn the camera off, then on again.

## Support this project

If this is useful to you, you can [☕ Buy Me a Coffee](https://buymeacoffee.com/shawn67).

## Change the edits

You need Python 3, LLVM (`llvm-mc` and `llvm-objcopy`), and
[openfugaku-tools](https://github.com/openfugaku/openfugaku-tools) at commit
`cba84f101c3dd0c348c18b0ba57ab13a479965c6`.

First make the unpacked firmware image. From the tools' folder, this writes it to `plain/ffboot.bin`:

    cargo run --release --bin fujimod-sd-card -- sd-boot-v1-startup x100vi-131 FPUPDATE.DAT plain

Then, from this folder:

    export FFBOOT=/path/to/plain/ffboot.bin OPENFUGAKU_TOOLS=/path/to/openfugaku-tools
    python3 edits/mk.py edits/out

To use a changed edit, copy its new value to `card-maker/builder/src/words.rs`, and update the
checksums in `card-maker/builder/src/lib.rs` after you have tested the result. Then rebuild the page as
`card-maker/README.md` describes. Don't share the
script's output, because it holds parts of Fujifilm's firmware.

## License

GNU General Public License, version 2 only. The card start-up code is openfugaku-tools, which has
the same license.

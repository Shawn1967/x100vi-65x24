# 65:24 card maker

Turns a person's own X100VI 1.31 `FPUPDATE.DAT` into the two SD card files that add 65:24.
GNU General Public License, version 2 only. The card start-up code is openfugaku-tools.

- `builder/` is the converter. It holds no Fujifilm code: `words.rs` lists the replaced words by
  address and new value, and `badges.rs` redraws the badges and menu lists from the person's file.
- `page.html` is the page. `build.py` puts the converter and these sources into it.

Build, with Rust and its `wasm32-unknown-unknown` target:

    cd builder && cargo build --release --target wasm32-unknown-unknown && cd ..
    python3 build.py

The converter refuses any input but X100VI 1.31 and stops unless both results have the
checksums in `builder/src/lib.rs`.

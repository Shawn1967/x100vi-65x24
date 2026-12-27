"""Put the converter and the sources into page.html, giving 65x24-card-maker.html."""

import base64
import json
from pathlib import Path

here = Path(__file__).parent
wasm = here / "builder/target/wasm32-unknown-unknown/release/x100vi_65x24_card.wasm"
names = [
    "README.md",
    "build.py",
    "page.html",
    "builder/Cargo.toml",
    "builder/src/lib.rs",
    "builder/src/badges.rs",
    "builder/src/words.rs",
]
sources = json.dumps({name: (here / name).read_text() for name in names})
page = (here / "page.html").read_text()
page = page.replace("/*WASM*/", base64.b64encode(wasm.read_bytes()).decode(), 1)
# Last, because the sources name the other marker too.
page = page.replace("/*SOURCES*/", sources.replace("<", "\\u003c"), 1)
(here / "65x24-card-maker.html").write_text(page)

"""Settings the other files share: the unpacked X100VI 1.31 image and the openfugaku-tools checkout."""

import hashlib
import os
import sys
from pathlib import Path

SHA256 = "f6ef845b4bb0d514ad1fed4cda27f3076bdc0102bc787dd539af7744789ac50a"

if not (os.environ.get("FFBOOT") and os.environ.get("OPENFUGAKU_TOOLS")):
    sys.exit("Set FFBOOT and OPENFUGAKU_TOOLS first. The README says how.")
IMAGE = Path(os.environ["FFBOOT"]).read_bytes()
if hashlib.sha256(IMAGE).hexdigest() != SHA256:
    sys.exit("FFBOOT is not the unpacked X100VI 1.31 image")
# The vector icon reader lives with the tools' X100V research.
sys.path.insert(0, str(Path(os.environ["OPENFUGAKU_TOOLS"]) / "research/x100v-65-24"))

"""X100VI 1.31 vector icons: table 0x68cfb0, 16-byte entries {u16 w,u16 h,u32 1,u64 addr}."""
import stock
import struct
import x100v_icons as X
D=stock.IMAGE; T=0x68cfb0
def ent(i,im=D): return struct.unpack_from('<2HIQ',im,T+16*i)

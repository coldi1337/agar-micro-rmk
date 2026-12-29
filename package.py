"""Package the linked Klink application without flashing hardware."""
from pathlib import Path
import json, struct, subprocess, lzma

base = 0x26000
elf = Path("target/thumbv7em-none-eabihf/release/rmk-nrf52840")
binary = elf.with_suffix(".bin")
subprocess.run(["arm-none-eabi-objcopy","-O","binary",elf,binary],check=True)
raw = binary.read_bytes()
sp, pc = struct.unpack_from("<II",raw)
assert 0x20000008 < sp <= 0x20040000 and sp % 8 == 0
assert pc & 1 and base < pc < base + len(raw)
assert Path("uid.bin").read_bytes() in raw
start = raw.index(b"\xfd7zXZ\x00")
decoder = lzma.LZMADecompressor()
assert json.loads(decoder.decompress(raw[start:])) == json.loads(Path("vial.json").read_text())
count = (len(raw)+255)//256
assert base + count*256 <= 0xe4000
data = bytearray()
for n in range(count):
    header = struct.pack("<8I",0x0A324655,0x9E5D5157,0x2000,base+256*n,256,n,count,0x59952840)
    data.extend(header + raw[n*256:n*256+256].ljust(256,b"\xff") + bytes(220) + struct.pack("<I",0x0AB16F30))
assert len(data)==512*count
assert b"".join(data[i+32:i+288] for i in range(0,len(data),512))[:len(raw)] == raw
Path("Agar-Micro-RMK.uf2").write_bytes(data)
print(f"{count} blocks, {base:#x} through {base+256*count-1:#x}")

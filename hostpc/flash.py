import serial
import time
import subprocess
import sys

from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey




ser = serial.Serial('/dev/ttyACM0', timeout=10, baudrate=230400)
subprocess.Popen(["bash", "reset.sh"], stderr=subprocess.DEVNULL)
ser.flush()


with open("firmware.bin", "rb") as f:
    b = f.read()

b += b"\x00" * (-len(b) % 8)
l = len(b) 
assert l % 8 == 0

ser.write(b"\xde")
time.sleep(0.020)
ser.write(b"\xad")
time.sleep(0.020)
ser.write(b"\xc0")
time.sleep(0.020)
ser.write(b"\xde")
time.sleep(0.020)

size_bytes = l.to_bytes(4, byteorder="little")
print(size_bytes)

# 3. Send each byte of the size with the 20ms delay
for byte in size_bytes:
    ser.write(bytes([byte]))
    time.sleep(0.020)

uid = int(sys.argv[1])
vnum = int(sys.argv[2])
sk = Ed25519PrivateKey.from_private_bytes(Path(f"keys/vendor_{uid}.key").read_bytes())
signature = sk.sign(uid.to_bytes(4, byteorder="little") + vnum.to_bytes(4, byteorder="little") + b)

for byte in uid.to_bytes(4, byteorder="little"):
    ser.write(bytes([byte]))
    time.sleep(0.020)

for byte in vnum.to_bytes(4, byteorder="little"):
    ser.write(bytes([byte]))
    time.sleep(0.020)

for i in signature:
    ser.write(i.to_bytes())
    print(i.to_bytes())
    time.sleep(0.020)

for i in b:
    ser.write(i.to_bytes())
    print(i.to_bytes())
    time.sleep(0.020)

if (len(b) % 8 != 0):
    for i in range(4):
        ser.write(b"\x00")

print("DONEKFDKLSJFKLSJ")

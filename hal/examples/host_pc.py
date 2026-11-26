import serial
import time
import subprocess

ser = serial.Serial('/dev/ttyACM0', timeout=10, baudrate=115200)
subprocess.Popen(["bash", "reset.sh"], stderr=subprocess.DEVNULL)
start_frame = bytes.fromhex("deadc0de")
buffer = b"\x00"*4
ser.flush()

# print("[*] Recieving startframe");
# while True:
#     buffer = (buffer + ser.read(1))[1:]
#     if buffer == start_frame: break
#     print("Debug:", buffer.hex())
# print("[*] Recieved startframe");
# buffer = b""
# print("[*] Recieving startframe");
# while True:
#     buffer += ser.read(1)
#     if start_frame in buffer: break
#     print("Debug:", buffer.hex())
# print("[*] Recieved startframe");


# from random import randint
# while True:
#     b = bytes([randint(0, 255)])
#     ser.read(1)
#     ser.write(b)
#     assert ser.read(1) == b
#     print("Passed")

ser.write(b"\xde")
time.sleep(0.020)
ser.write(b"\xad")
time.sleep(0.020)
ser.write(b"\xc0")
time.sleep(0.020)
ser.write(b"\xde")
time.sleep(0.020)

ser.write(b"\x80")
time.sleep(0.020)
ser.write(b"\x02")
time.sleep(0.020)
ser.write(b"\x00")
time.sleep(0.020)
ser.write(b"\x00")
time.sleep(0.020)

with open("firmware.bin", "rb") as f:
    b = f.read();

for i in b:
    ser.write(i.to_bytes())
    print(i.to_bytes())
    time.sleep(0.020)

ser.write(b"\x00")
time.sleep(0.020)
ser.write(b"\x00")
time.sleep(0.020)
ser.write(b"\x00")
time.sleep(0.020)
ser.write(b"\x00")
time.sleep(0.020)

print("DONEKFDKLSJFKLSJ")
# buffer = b""
# print("[*] Recieving startframe");
# while True:
#     buffer += ser.read(1)
    # if start_frame in buffer: break
    # print("Debug:", buffer.hex())
# print("[*] Recieved startframe");
#
#
# buf = b""
# for i in range(636):
#     c = ser.read(1)
#     buf += c
#     print(buf)
#
# print(buf)
# print(buf == b)

import serial
import time
import subprocess
import sys

ser = serial.Serial('/dev/ttyACM0', timeout=10, baudrate=230400)
subprocess.Popen(["bash", "reset.sh"], stderr=subprocess.DEVNULL)
ser.flush()

ser.write(b"\xde")
time.sleep(0.020)
ser.write(b"\xad")
time.sleep(0.020)
ser.write(b"\xbe")
time.sleep(0.020)
ser.write(b"\xef")
time.sleep(0.020)

ser.write(int(sys.argv[1]).to_bytes())

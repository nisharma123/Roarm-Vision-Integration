import sys, os, time
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import serial
import config

ser = serial.Serial(config.SERIAL_PORT, baudrate=115200, timeout=1, dsrdtr=None)
ser.setRTS(False)
ser.setDTR(False)
time.sleep(2)

ser.reset_input_buffer()
ser.write(b'{"T":105}\n')          # feedback request, per Waveshare docs

end = time.time() + 3
while time.time() < end:
    line = ser.readline().decode(errors="ignore").strip()
    if line:
        print(line)
ser.close()
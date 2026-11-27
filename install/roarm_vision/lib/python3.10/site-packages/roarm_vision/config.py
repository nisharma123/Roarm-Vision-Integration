# ---------- Mode ----------
USE_REAL_ARM = False            # keep False until the dry run looks right
SERIAL_PORT = "/dev/ttyUSB0"    # check with: ls /dev/ttyUSB* /dev/ttyACM*
CAM_INDEX = 0

# ---------- Control ----------
KP_PAN = 0.20                   # radians per unit of error, per command
KP_TILT = 0.15
DEAD_ZONE = 0.06                # ignore errors smaller than 6% of the frame
SMOOTH = 0.4                    # 0..1, higher = smoother but laggier
SEND_INTERVAL = 0.08            # seconds between commands (~12 Hz)
PAN_SIGN = 1                    # flip to -1 if the arm turns away from the face
TILT_SIGN = 1

# ---------- Arm (units from the Waveshare docs: radians) ----------
BASE_HOME, ELBOW_HOME = 0.0, 1.570796
BASE_LIMITS = (-1.2, 1.2)       # hardware allows +-3.14, this is conservative
ELBOW_LIMITS = (1.0, 2.2)       # hardware allows 0..3.14
SPD = 200                       # steps/s (0 = max speed, avoid)
ACC = 10
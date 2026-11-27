import sys, os
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import config
from arm import RealArm

STEP = 0.1   # radians (~6 degrees), small on purpose
clamp = lambda v, lo, hi: max(lo, min(hi, v))

arm = RealArm(config.SERIAL_PORT)
base, elbow = arm.base, arm.elbow

print("a = base left | d = base right | w = elbow up | s = elbow down")
print("h = home | q = quit   (press Enter after each key)")

while True:
    k = input("> ").strip().lower()
    if k == "q":
        break
    elif k == "a":
        base += STEP        # increasing base angle turns LEFT (Waveshare docs)
    elif k == "d":
        base -= STEP
    elif k == "w":
        elbow -= STEP       # decreasing elbow angle rotates UP
    elif k == "s":
        elbow += STEP
    elif k == "h":
        base, elbow = config.BASE_HOME, config.ELBOW_HOME
    else:
        continue
    base = clamp(base, *config.BASE_LIMITS)
    elbow = clamp(elbow, *config.ELBOW_LIMITS)
    arm.move(base, elbow)

arm.move(config.BASE_HOME, config.ELBOW_HOME)
arm.close()
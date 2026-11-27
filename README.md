# Roarm-Vision-Integration

Integrated real-time face tracking using the **MediaPipe BlazeFace** model in `roarm-ws-em0` with a **USB webcam** and **OpenCV**.

## Overview
- **Hardware:** Waveshare RoArm-M2-S Robotic Arm + USB Webcam
- **Framework:** ROS2 Humble
- **Vision Stack:** OpenCV + MediaPipe BlazeFace

---

## 1. Environment Setup
From a terminal, source the ROS2 environment and your workspace first. **Every new terminal session requires this:**

```bash
source /opt/ros/humble/setup.bash
source ~/roarm_ros_ws/install/setup.bash
```

*(Optional)* If you modified the code and built the package without `--symlink-install`, rebuild before launching:

```bash
cd ~/roarm_ros_ws && colcon build --packages-select roarm_face_tracking && source install/setup.bash
```

---

## 2. Running Face Tracking

### Dry Run (Simulation / No Arm)
Runs the vision pipeline without moving the physical arm (`dry_run` defaults to `true`):

```bash
ros2 launch roarm_face_tracking face_tracking.launch.py
```

### Real Arm Execution
> **Safety Note:** Before running with the real arm, ensure the workspace around the robot is clear and close any other programs using the serial port.

```bash
ros2 launch roarm_face_tracking face_tracking.launch.py dry_run:=false port:=/dev/ttyUSB0
```

* **Finding your serial port:** If you aren't sure which port the arm is connected to, check with:
  ```bash
  ls /dev/ttyUSB* /dev/ttyACM*
  ```

---

## 3. Live Demo & Shutdown

### Monitoring Commands
Open a second terminal (remember to source both setup files again) to display live JSON commands sent to the arm:

```bash
ros2 topic echo /roarm/json_cmd
```

### Stopping the Nodes
* Press **`Ctrl + C`** in the launch terminal to cleanly stop all three nodes.

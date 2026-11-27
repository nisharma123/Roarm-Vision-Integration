# Roarm-Vision-Integration

I integrated face tracking using MediaPipe BlazeFace model in `roarm-ws-em0` using a USB webcam and OpenCV.

## Overview
- **Hardware:** Waveshare RoArm-M2-S robotic arm + USB Webcam
- **Framework:** ROS2 Humble
- **Vision Stack:** OpenCV + MediaPipe BlazeFace

From a terminal, source the workspace first. Each new terminal needs this.

bash
source /opt/ros/humble/setup.bash
source ~/roarm_ros_ws/install/setup.bash

Dry run (no arm, dry_run defaults to true):

bash
ros2 launch roarm_face_tracking face_tracking.launch.py

Real arm:

bash
ros2 launch roarm_face_tracking face_tracking.launch.py dry_run:=false port:=/dev/ttyUSB0

If you're not sure of the port, check with ls /dev/ttyUSB* /dev/ttyACM*. Close anything else that uses the serial port first.

For the demo, open a second terminal (source both files again) so you can show the commands:

bash
ros2 topic echo /roarm/json_cmd

If you changed the code and the package was built without --symlink-install, rebuild first:

bash
cd ~/roarm_ros_ws && colcon build --packages-select roarm_face_tracking && source install/setup.bash

Press Ctrl+C in the launch terminal to stop all three nodes. Before presenting, run the real-arm command once as a rehearsal, with the area around the arm clear.

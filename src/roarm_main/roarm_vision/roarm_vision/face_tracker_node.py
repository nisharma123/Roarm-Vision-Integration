import os
import cv2
import rclpy
from rclpy.node import Node
from geometry_msgs.msg import Point
from ament_index_python.packages import get_package_share_directory
from roarm_vision.vision import FaceTracker


class FaceTrackerNode(Node):
    def __init__(self):
        super().__init__("face_tracker_node")
        default_model = os.path.join(
            get_package_share_directory("roarm_vision"),
            "models", "blaze_face_short_range.tflite")
        self.declare_parameter("cam_index", 0)
        self.declare_parameter("model_path", default_model)
        self.declare_parameter("show_window", True)

        self.tracker = FaceTracker(self.get_parameter("model_path").value)
        self.cap = cv2.VideoCapture(self.get_parameter("cam_index").value)
        self.show = self.get_parameter("show_window").value

        # x = err_x, y = err_y, z = 1.0 if a face is detected, else 0.0
        self.pub = self.create_publisher(Point, "/face/error", 10)
        self.create_timer(1 / 30, self.tick)

    def tick(self):
        ok, frame = self.cap.read()
        if not ok:
            return
        r = self.tracker.process(frame)          # frame is NOT flipped
        msg = Point()
        if r is not None:
            msg.x, msg.y, msg.z = float(r.err_x), float(r.err_y), 1.0
        self.pub.publish(msg)
        if self.show:
            self.tracker.draw(frame, r)
            cv2.imshow("face_tracker_node", frame)
            cv2.waitKey(1)

    def destroy_node(self):
        self.cap.release()
        self.tracker.close()
        super().destroy_node()


def main():
    rclpy.init()
    node = FaceTrackerNode()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()
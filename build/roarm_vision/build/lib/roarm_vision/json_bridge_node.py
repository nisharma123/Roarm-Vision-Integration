import json
import time
import rclpy
from rclpy.node import Node
from std_msgs.msg import String

# Commands from Waveshare's docs: home, joints, feedback, torque, etc.
ALLOWED_T = {100, 101, 102, 105, 106, 121, 122, 210}


class JsonBridge(Node):
    def __init__(self):
        super().__init__("json_bridge_node")
        self.declare_parameter("port", "/dev/ttyUSB0")
        self.declare_parameter("baud", 115200)
        self.declare_parameter("dry_run", True)

        self.dry = self.get_parameter("dry_run").value
        self.ser = None
        if not self.dry:
            import serial
            self.ser = serial.Serial(self.get_parameter("port").value,
                                     self.get_parameter("baud").value,
                                     timeout=0.05, dsrdtr=None)
            self.ser.setRTS(False)     # as in Waveshare's demo
            self.ser.setDTR(False)
            time.sleep(2)
        self.get_logger().info("DRY RUN (no serial)" if self.dry else "REAL ARM connected")

        self.create_subscription(String, "/roarm/json_cmd", self.on_cmd, 10)
        self.fb_pub = self.create_publisher(String, "/roarm/feedback", 10)
        self.create_timer(0.05, self.read_feedback)

    def on_cmd(self, msg: String):
        try:
            cmd = json.loads(msg.data)
            if cmd.get("T") not in ALLOWED_T:
                raise ValueError(f"T={cmd.get('T')} not allowed")
        except Exception as e:
            self.get_logger().warn(f"Rejected command: {e}")
            return
        if self.ser:
            self.ser.write(msg.data.encode() + b"\n")

    def read_feedback(self):
        if self.ser and self.ser.in_waiting:
            line = self.ser.readline().decode(errors="ignore").strip()
            if line:
                self.fb_pub.publish(String(data=line))

    def destroy_node(self):
        if self.ser:
            self.ser.close()
        super().destroy_node()


def main():
    rclpy.init()
    node = JsonBridge()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()
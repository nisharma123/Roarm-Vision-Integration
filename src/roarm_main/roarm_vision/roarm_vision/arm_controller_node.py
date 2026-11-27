import json
import rclpy
from rclpy.node import Node
from geometry_msgs.msg import Point
from std_msgs.msg import String

clamp = lambda v, lo, hi: max(lo, min(hi, v))

DEFAULTS = {
    "kp_pan": 0.20, "kp_tilt": 0.15, "dead_zone": 0.06, "smooth": 0.4,
    "send_interval": 0.08, "pan_sign": 1, "tilt_sign": 1,
    "base_min": -1.2, "base_max": 1.2, "elbow_min": 1.0, "elbow_max": 2.2,
    "base_home": 0.0, "elbow_home": 1.570796, "spd": 200, "acc": 10,
}


class ArmController(Node):
    def __init__(self):
        super().__init__("arm_controller_node")
        for k, v in DEFAULTS.items():
            self.declare_parameter(k, v)
        self.p = lambda n: self.get_parameter(n).value

        self.base = self.p("base_home")
        self.elbow = self.p("elbow_home")
        self.sm_x = self.sm_y = 0.0
        self.last_send = 0.0

        self.pub = self.create_publisher(String, "/roarm/json_cmd", 10)
        self.create_subscription(Point, "/face/error", self.on_face, 10)
        self.home_timer = self.create_timer(2.0, self.go_home)   # wait for bridge

    def go_home(self):
        self.home_timer.cancel()
        self.send()

    def send(self):
        cmd = {"T": 102, "base": round(self.base, 3), "shoulder": 0,
               "elbow": round(self.elbow, 3), "hand": 3.14,
               "spd": self.p("spd"), "acc": self.p("acc")}
        text = json.dumps(cmd)
        self.pub.publish(String(data=text))
        self.get_logger().info(text)

    def on_face(self, msg: Point):
        if msg.z < 0.5:                       # no face: hold position
            self.sm_x = self.sm_y = 0.0
            return

        s = self.p("smooth")
        self.sm_x = s * self.sm_x + (1 - s) * msg.x
        self.sm_y = s * self.sm_y + (1 - s) * msg.y

        now = self.get_clock().now().nanoseconds / 1e9
        if now - self.last_send < self.p("send_interval"):
            return
        self.last_send = now

        dz = self.p("dead_zone")
        new_base, new_elbow = self.base, self.elbow
        if abs(self.sm_x) > dz:
            new_base = clamp(self.base - self.p("pan_sign") * self.p("kp_pan") * self.sm_x,
                             self.p("base_min"), self.p("base_max"))
        if abs(self.sm_y) > dz:
            new_elbow = clamp(self.elbow + self.p("tilt_sign") * self.p("kp_tilt") * self.sm_y,
                              self.p("elbow_min"), self.p("elbow_max"))

        if abs(new_base - self.base) > 1e-4 or abs(new_elbow - self.elbow) > 1e-4:
            self.base, self.elbow = new_base, new_elbow
            self.send()


def main():
    rclpy.init()
    node = ArmController()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()
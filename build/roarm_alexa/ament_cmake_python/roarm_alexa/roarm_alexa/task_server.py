#!/usr/bin/env python3


import rclpy
from rclpy.node import Node
from rclpy.action import ActionServer
from roarm_msgs.action import RoarmTask
from moveit.planning import MoveItPy
from moveit.core.robot_state import RobotState
import numpy as np

class TaskServer(Node):
    def __init__(self):
        super().__init__('task_server')
        self.get_logger().info("Task Server is running...")
        self._action_server = ActionServer(
            self, RoarmTask, 'task_server', self.execute_callback)
        self.roarm = MoveItPy(node_name="moveit_py")
        self.roarm_arm = self.roarm.get_planning_component("arm")

    def execute_callback(self, goal_handle):
        self.get_logger().info("Recieved goal request with task_number: %d" % goal_handle.request.task_number)

        arm_state = RobotState(self.roarm.get_robot_model())

        arm_joint_goal = []

        if goal_handle.request.task_number == 0:  # wake up
            arm_joint_goal = np.array([0.0, 0.0, 1.57, 0.0])
        elif goal_handle.request.task_number == 1:  # track face 
            arm_joint_goal = np.array([0.0, 0.0, 0.0, 0.0])
        elif goal_handle.request.task_number == 2:  # sleep
            arm_joint_goal = np.array([0.0, 0.0, 2.96, 0.0])
        else:
            self.get_logger().error("Invalid task_number: %d" % goal_handle.request.task_number)
            goal_handle.abort()
            return RoarmTask.Result()

        arm_state.set_joint_group_positions("arm", arm_joint_goal)

        self.roarm_arm.set_start_state_to_current_state()

        self.roarm_arm.set_goal_state(robot_state=arm_state)

        arm_plan_result = self.roarm_arm.plan()

        if arm_plan_result:
            self.get_logger().info("Plan found, executing...")
            self.roarm_arm.execute(arm_plan_result.trajectory, controllers=[])
            
        self.get_logger().info("Execution complete.")
        goal_handle.succeed()
        result = RoarmTask.Result()
        result.success = True
        return result
        

def main():
    rclpy.init()
    node = TaskServer()
    rclpy.spin(node)
    # node.destroy_node()
    # rclpy.shutdown()

if __name__ == '__main__':
    main()
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node
from launch_ros.parameter_descriptions import ParameterValue


def generate_launch_description():
    return LaunchDescription([
        DeclareLaunchArgument("dry_run", default_value="true"),
        DeclareLaunchArgument("port", default_value="/dev/ttyUSB0"),
        Node(package="roarm_vision", executable="face_tracker_node",
             output="screen"),
        Node(package="roarm_vision", executable="arm_controller_node",
             output="screen"),
        Node(package="roarm_vision", executable="json_bridge_node",
             output="screen",
             parameters=[{
                 "dry_run": ParameterValue(LaunchConfiguration("dry_run"), value_type=bool),
                 "port": LaunchConfiguration("port"),
             }]),
    ])
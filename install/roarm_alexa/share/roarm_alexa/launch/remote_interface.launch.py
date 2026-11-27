import os
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.conditions import UnlessCondition, IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node
from moveit_configs_utils import MoveItConfigsBuilder
from ament_index_python.packages import get_package_share_directory
from launch_ros.parameter_descriptions import ParameterValue


def generate_launch_description():

    is_sim_arg = DeclareLaunchArgument(
        "is_sim",
        default_value="True"
    )

    use_python_arg = DeclareLaunchArgument(
        "use_python",
        default_value="False",
    )

    use_python = LaunchConfiguration("use_python")
    is_sim = LaunchConfiguration("is_sim")

    dry_run_arg = DeclareLaunchArgument("dry_run", default_value="false")
    port_arg = DeclareLaunchArgument("port", default_value="/dev/ttyUSB0")
    use_tracker_arg = DeclareLaunchArgument("use_tracker", default_value="false")

    task_server_node = Node(
        package="roarm_alexa",
        executable="task_server_node",
        condition=UnlessCondition(use_python),
        parameters=[{"use_sim_time": is_sim}]
    )

    moveit_config = (
        MoveItConfigsBuilder("arduinobot", package_name="roarm_moveit")
        .robot_description(file_path=os.path.join(
            get_package_share_directory("roarm_description"),
            "urdf",
            "roarm_description.urdf"
            )
        )
        .robot_description_semantic(file_path="config/roarm_description.srdf")
        .robot_description_kinematics(file_path="config/kinematics.yaml")
        .trajectory_execution(file_path="config/moveit_controllers.yaml")
        .to_moveit_configs()
    )

    task_server_node_py = Node(
        package="roarm_alexa",
        executable="task_server.py",
        condition=IfCondition(use_python),
        parameters=[moveit_config.to_dict(),
                    {"use_sim_time": is_sim}]
    )

    face_tracker_node = Node(
        package="roarm_vision",
        executable="face_tracker_node",
        output="screen",
        condition=IfCondition(LaunchConfiguration("use_tracker")),
    )

    json_bridge_node = Node(
        package="roarm_vision",
        executable="json_bridge_node",
        output="screen",
        parameters=[{
            "dry_run": ParameterValue(LaunchConfiguration("dry_run"), value_type=bool),
            "port": LaunchConfiguration("port"),
        }]
    )

    alexa_interface_node = Node(
        package="roarm_alexa",
        executable="alexa_interface.py",
        parameters=[{"use_sim_time": is_sim}]
    )

    return LaunchDescription([
        use_python_arg,
        is_sim_arg,
        use_tracker_arg,
        task_server_node,
        task_server_node_py,
        alexa_interface_node,
        json_bridge_node,
        face_tracker_node,
        dry_run_arg,
    ])
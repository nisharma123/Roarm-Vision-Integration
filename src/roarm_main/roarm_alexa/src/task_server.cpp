#include <rclcpp/rclcpp.hpp>
#include <rclcpp_action/rclcpp_action.hpp>
#include <rclcpp_components/register_node_macro.hpp>
#include "roarm_msgs/action/roarm_task.hpp"
#include <moveit/move_group_interface/move_group_interface.h>
#include <std_msgs/msg/bool.hpp>

#include <memory>

using namespace std::placeholders;

namespace roarm_alexa
{
class TaskServer : public rclcpp::Node
{
public:
  explicit TaskServer(const rclcpp::NodeOptions& options = rclcpp::NodeOptions())
    : Node("task_server", options)
  {
    RCLCPP_INFO(get_logger(), "Starting the Server");
    action_server_ = rclcpp_action::create_server<roarm_msgs::action::RoarmTask>(
        this, "task_server", std::bind(&TaskServer::goalCallback, this, _1, _2),
        std::bind(&TaskServer::cancelCallback, this, _1),
        std::bind(&TaskServer::acceptedCallback, this, _1));
  }

private:
  rclcpp_action::Server<roarm_msgs::action::RoarmTask>::SharedPtr action_server_;
  rclcpp::Publisher<std_msgs::msg::Bool>::SharedPtr start_tracking_pub_;
  
  std::shared_ptr<moveit::planning_interface::MoveGroupInterface> arm_move_group, gripper_move_group;
  std::vector<double> arm_joint_goal, gripper_joint_goal;

  rclcpp_action::GoalResponse goalCallback(
      const rclcpp_action::GoalUUID& uuid,
      std::shared_ptr<const roarm_msgs::action::RoarmTask::Goal> goal)
  {
    RCLCPP_INFO(get_logger(), "Received goal request with id %d", goal->task_number);
    (void)uuid;
    return rclcpp_action::GoalResponse::ACCEPT_AND_EXECUTE;
  }

  rclcpp_action::CancelResponse cancelCallback(
      const std::shared_ptr<rclcpp_action::ServerGoalHandle<roarm_msgs::action::RoarmTask>> goal_handle)
  {
    (void)goal_handle;
    RCLCPP_INFO(get_logger(), "Received request to cancel goal");
    auto arm_move_group_cancel = moveit::planning_interface::MoveGroupInterface(shared_from_this(), "hand");
    auto gripper_move_group_cancel = moveit::planning_interface::MoveGroupInterface(shared_from_this(), "gripper");
    arm_move_group_cancel.stop();
    gripper_move_group_cancel.stop();
    return rclcpp_action::CancelResponse::ACCEPT;
  }

  void acceptedCallback(
      const std::shared_ptr<rclcpp_action::ServerGoalHandle<roarm_msgs::action::RoarmTask>> goal_handle)
  {
    std::thread{ std::bind(&TaskServer::execute, this, _1), goal_handle }.detach();
  }

  void execute(const std::shared_ptr<rclcpp_action::ServerGoalHandle<roarm_msgs::action::RoarmTask>> goal_handle)
  {
    RCLCPP_INFO(get_logger(), "Executing goal");
    auto result = std::make_shared<roarm_msgs::action::RoarmTask::Result>();

    int task_num = goal_handle->get_goal()->task_number;

    // === TASK 1: FACE TRACKING MODE ===
    if (task_num == 1)
    {
      RCLCPP_INFO(get_logger(), "Task 1: Shutting down MoveIt to clear hardware conflicts...");

      // Automatically kill the MoveIt move_group node to release control of the hardware
      std::system("ros2 node kill /move_group &");
      
      // Give it a brief moment to release, then launch the vision stack with the explicit port
      std::this_thread::sleep_for(std::chrono::milliseconds(500));
      
      RCLCPP_INFO(get_logger(), "Spawning vision stack...");
      int ret = std::system("ros2 launch roarm_vision face_tracking.launch.py dry_run:=false port:=/dev/ttyUSB0 &");

      if (ret == 0)
      {
        result->success = true;
        goal_handle->succeed(result);
        RCLCPP_INFO(get_logger(), "Face tracking active and controlling hardware!");
      }
      else
      {
        RCLCPP_ERROR(get_logger(), "Failed to launch vision stack!");
        result->success = false;
        goal_handle->abort(result);
      }
      return;
    }
    // === TASKS 0 & 2: STANDARD MOVEIT PLANNING ===
    if (!arm_move_group)
    {
      arm_move_group = std::make_shared<moveit::planning_interface::MoveGroupInterface>(shared_from_this(), "hand");
    }
    if (!gripper_move_group)
    {
      gripper_move_group = std::make_shared<moveit::planning_interface::MoveGroupInterface>(shared_from_this(), "gripper");
    }

    if (task_num == 0)
    {
      arm_joint_goal = {0.0, 0.0, 1.57};
      gripper_joint_goal = {0.0};
    }
    else if (task_num == 2)
    {
      arm_joint_goal = {0.0, 0.0, 0.0};
      gripper_joint_goal = {0.0};
    }
    else
    {
      RCLCPP_ERROR(get_logger(), "Invalid Task Number");
      result->success = false;
      goal_handle->abort(result);
      return;
    }

    arm_move_group->setStartState(*arm_move_group->getCurrentState());
    gripper_move_group->setStartState(*gripper_move_group->getCurrentState());

    bool arm_within_bounds = arm_move_group->setJointValueTarget(arm_joint_goal);
    bool gripper_within_bounds = gripper_move_group->setJointValueTarget(gripper_joint_goal);
    if (!arm_within_bounds || !gripper_within_bounds)
    {
      RCLCPP_WARN(get_logger(),
                  "Target joint position(s) were outside of limits, but we will plan and clamp to the limits");
    }

    moveit::planning_interface::MoveGroupInterface::Plan arm_plan;
    moveit::planning_interface::MoveGroupInterface::Plan gripper_plan;
    bool arm_plan_success = (arm_move_group->plan(arm_plan) == moveit::core::MoveItErrorCode::SUCCESS);
    bool gripper_plan_success = (gripper_move_group->plan(gripper_plan) == moveit::core::MoveItErrorCode::SUCCESS);
    
    if (arm_plan_success && gripper_plan_success)
    {
      RCLCPP_INFO(get_logger(), "Planner SUCCEED, moving the arm and the gripper");
      arm_move_group->move();
      gripper_move_group->move();
    }
    else
    {
      RCLCPP_ERROR(get_logger(), "One or more planners failed!");
      result->success = false;
      goal_handle->abort(result);
      return;
    }
  
    result->success = true;
    goal_handle->succeed(result);
    RCLCPP_INFO(get_logger(), "Goal succeeded");
  }
};
}  // namespace roarm_alexa

RCLCPP_COMPONENTS_REGISTER_NODE(roarm_alexa::TaskServer)
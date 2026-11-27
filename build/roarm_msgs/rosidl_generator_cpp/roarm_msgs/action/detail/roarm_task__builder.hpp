// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from roarm_msgs:action/RoarmTask.idl
// generated code does not contain a copyright notice

#ifndef ROARM_MSGS__ACTION__DETAIL__ROARM_TASK__BUILDER_HPP_
#define ROARM_MSGS__ACTION__DETAIL__ROARM_TASK__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "roarm_msgs/action/detail/roarm_task__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_Goal_task_number
{
public:
  Init_RoarmTask_Goal_task_number()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::roarm_msgs::action::RoarmTask_Goal task_number(::roarm_msgs::action::RoarmTask_Goal::_task_number_type arg)
  {
    msg_.task_number = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_Goal msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_Goal>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_Goal_task_number();
}

}  // namespace roarm_msgs


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_Result_success
{
public:
  Init_RoarmTask_Result_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::roarm_msgs::action::RoarmTask_Result success(::roarm_msgs::action::RoarmTask_Result::_success_type arg)
  {
    msg_.success = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_Result msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_Result>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_Result_success();
}

}  // namespace roarm_msgs


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_Feedback_percentage
{
public:
  Init_RoarmTask_Feedback_percentage()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::roarm_msgs::action::RoarmTask_Feedback percentage(::roarm_msgs::action::RoarmTask_Feedback::_percentage_type arg)
  {
    msg_.percentage = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_Feedback msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_Feedback>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_Feedback_percentage();
}

}  // namespace roarm_msgs


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_SendGoal_Request_goal
{
public:
  explicit Init_RoarmTask_SendGoal_Request_goal(::roarm_msgs::action::RoarmTask_SendGoal_Request & msg)
  : msg_(msg)
  {}
  ::roarm_msgs::action::RoarmTask_SendGoal_Request goal(::roarm_msgs::action::RoarmTask_SendGoal_Request::_goal_type arg)
  {
    msg_.goal = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_SendGoal_Request msg_;
};

class Init_RoarmTask_SendGoal_Request_goal_id
{
public:
  Init_RoarmTask_SendGoal_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RoarmTask_SendGoal_Request_goal goal_id(::roarm_msgs::action::RoarmTask_SendGoal_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_RoarmTask_SendGoal_Request_goal(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_SendGoal_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_SendGoal_Request>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_SendGoal_Request_goal_id();
}

}  // namespace roarm_msgs


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_SendGoal_Response_stamp
{
public:
  explicit Init_RoarmTask_SendGoal_Response_stamp(::roarm_msgs::action::RoarmTask_SendGoal_Response & msg)
  : msg_(msg)
  {}
  ::roarm_msgs::action::RoarmTask_SendGoal_Response stamp(::roarm_msgs::action::RoarmTask_SendGoal_Response::_stamp_type arg)
  {
    msg_.stamp = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_SendGoal_Response msg_;
};

class Init_RoarmTask_SendGoal_Response_accepted
{
public:
  Init_RoarmTask_SendGoal_Response_accepted()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RoarmTask_SendGoal_Response_stamp accepted(::roarm_msgs::action::RoarmTask_SendGoal_Response::_accepted_type arg)
  {
    msg_.accepted = std::move(arg);
    return Init_RoarmTask_SendGoal_Response_stamp(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_SendGoal_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_SendGoal_Response>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_SendGoal_Response_accepted();
}

}  // namespace roarm_msgs


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_GetResult_Request_goal_id
{
public:
  Init_RoarmTask_GetResult_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::roarm_msgs::action::RoarmTask_GetResult_Request goal_id(::roarm_msgs::action::RoarmTask_GetResult_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_GetResult_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_GetResult_Request>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_GetResult_Request_goal_id();
}

}  // namespace roarm_msgs


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_GetResult_Response_result
{
public:
  explicit Init_RoarmTask_GetResult_Response_result(::roarm_msgs::action::RoarmTask_GetResult_Response & msg)
  : msg_(msg)
  {}
  ::roarm_msgs::action::RoarmTask_GetResult_Response result(::roarm_msgs::action::RoarmTask_GetResult_Response::_result_type arg)
  {
    msg_.result = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_GetResult_Response msg_;
};

class Init_RoarmTask_GetResult_Response_status
{
public:
  Init_RoarmTask_GetResult_Response_status()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RoarmTask_GetResult_Response_result status(::roarm_msgs::action::RoarmTask_GetResult_Response::_status_type arg)
  {
    msg_.status = std::move(arg);
    return Init_RoarmTask_GetResult_Response_result(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_GetResult_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_GetResult_Response>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_GetResult_Response_status();
}

}  // namespace roarm_msgs


namespace roarm_msgs
{

namespace action
{

namespace builder
{

class Init_RoarmTask_FeedbackMessage_feedback
{
public:
  explicit Init_RoarmTask_FeedbackMessage_feedback(::roarm_msgs::action::RoarmTask_FeedbackMessage & msg)
  : msg_(msg)
  {}
  ::roarm_msgs::action::RoarmTask_FeedbackMessage feedback(::roarm_msgs::action::RoarmTask_FeedbackMessage::_feedback_type arg)
  {
    msg_.feedback = std::move(arg);
    return std::move(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_FeedbackMessage msg_;
};

class Init_RoarmTask_FeedbackMessage_goal_id
{
public:
  Init_RoarmTask_FeedbackMessage_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RoarmTask_FeedbackMessage_feedback goal_id(::roarm_msgs::action::RoarmTask_FeedbackMessage::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_RoarmTask_FeedbackMessage_feedback(msg_);
  }

private:
  ::roarm_msgs::action::RoarmTask_FeedbackMessage msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::roarm_msgs::action::RoarmTask_FeedbackMessage>()
{
  return roarm_msgs::action::builder::Init_RoarmTask_FeedbackMessage_goal_id();
}

}  // namespace roarm_msgs

#endif  // ROARM_MSGS__ACTION__DETAIL__ROARM_TASK__BUILDER_HPP_

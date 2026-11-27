// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from roarm_msgs:action/RoarmTask.idl
// generated code does not contain a copyright notice

#ifndef ROARM_MSGS__ACTION__DETAIL__ROARM_TASK__STRUCT_H_
#define ROARM_MSGS__ACTION__DETAIL__ROARM_TASK__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_Goal
{
  int32_t task_number;
} roarm_msgs__action__RoarmTask_Goal;

// Struct for a sequence of roarm_msgs__action__RoarmTask_Goal.
typedef struct roarm_msgs__action__RoarmTask_Goal__Sequence
{
  roarm_msgs__action__RoarmTask_Goal * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_Goal__Sequence;


// Constants defined in the message

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_Result
{
  bool success;
} roarm_msgs__action__RoarmTask_Result;

// Struct for a sequence of roarm_msgs__action__RoarmTask_Result.
typedef struct roarm_msgs__action__RoarmTask_Result__Sequence
{
  roarm_msgs__action__RoarmTask_Result * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_Result__Sequence;


// Constants defined in the message

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_Feedback
{
  int32_t percentage;
} roarm_msgs__action__RoarmTask_Feedback;

// Struct for a sequence of roarm_msgs__action__RoarmTask_Feedback.
typedef struct roarm_msgs__action__RoarmTask_Feedback__Sequence
{
  roarm_msgs__action__RoarmTask_Feedback * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_Feedback__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
#include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'goal'
#include "roarm_msgs/action/detail/roarm_task__struct.h"

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_SendGoal_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
  roarm_msgs__action__RoarmTask_Goal goal;
} roarm_msgs__action__RoarmTask_SendGoal_Request;

// Struct for a sequence of roarm_msgs__action__RoarmTask_SendGoal_Request.
typedef struct roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence
{
  roarm_msgs__action__RoarmTask_SendGoal_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'stamp'
#include "builtin_interfaces/msg/detail/time__struct.h"

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_SendGoal_Response
{
  bool accepted;
  builtin_interfaces__msg__Time stamp;
} roarm_msgs__action__RoarmTask_SendGoal_Response;

// Struct for a sequence of roarm_msgs__action__RoarmTask_SendGoal_Response.
typedef struct roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence
{
  roarm_msgs__action__RoarmTask_SendGoal_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_GetResult_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
} roarm_msgs__action__RoarmTask_GetResult_Request;

// Struct for a sequence of roarm_msgs__action__RoarmTask_GetResult_Request.
typedef struct roarm_msgs__action__RoarmTask_GetResult_Request__Sequence
{
  roarm_msgs__action__RoarmTask_GetResult_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_GetResult_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'result'
// already included above
// #include "roarm_msgs/action/detail/roarm_task__struct.h"

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_GetResult_Response
{
  int8_t status;
  roarm_msgs__action__RoarmTask_Result result;
} roarm_msgs__action__RoarmTask_GetResult_Response;

// Struct for a sequence of roarm_msgs__action__RoarmTask_GetResult_Response.
typedef struct roarm_msgs__action__RoarmTask_GetResult_Response__Sequence
{
  roarm_msgs__action__RoarmTask_GetResult_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_GetResult_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'feedback'
// already included above
// #include "roarm_msgs/action/detail/roarm_task__struct.h"

/// Struct defined in action/RoarmTask in the package roarm_msgs.
typedef struct roarm_msgs__action__RoarmTask_FeedbackMessage
{
  unique_identifier_msgs__msg__UUID goal_id;
  roarm_msgs__action__RoarmTask_Feedback feedback;
} roarm_msgs__action__RoarmTask_FeedbackMessage;

// Struct for a sequence of roarm_msgs__action__RoarmTask_FeedbackMessage.
typedef struct roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence
{
  roarm_msgs__action__RoarmTask_FeedbackMessage * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // ROARM_MSGS__ACTION__DETAIL__ROARM_TASK__STRUCT_H_

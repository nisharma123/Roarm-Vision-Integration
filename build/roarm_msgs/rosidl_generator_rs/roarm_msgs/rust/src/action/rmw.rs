
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_Goal() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_Goal__init(msg: *mut RoarmTask_Goal) -> bool;
    fn roarm_msgs__action__RoarmTask_Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Goal>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Goal>);
    fn roarm_msgs__action__RoarmTask_Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Goal>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub task_number: i32,

}



impl Default for RoarmTask_Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_Goal__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_Goal where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_Goal() }
  }
}


#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_Result() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_Result__init(msg: *mut RoarmTask_Result) -> bool;
    fn roarm_msgs__action__RoarmTask_Result__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Result>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_Result__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Result>);
    fn roarm_msgs__action__RoarmTask_Result__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_Result>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Result>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_Result
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for RoarmTask_Result {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_Result__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_Result__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_Result {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Result__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Result__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Result__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_Result {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_Result where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_Result";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_Result() }
  }
}


#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_Feedback() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_Feedback__init(msg: *mut RoarmTask_Feedback) -> bool;
    fn roarm_msgs__action__RoarmTask_Feedback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Feedback>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_Feedback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Feedback>);
    fn roarm_msgs__action__RoarmTask_Feedback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_Feedback>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_Feedback>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_Feedback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_Feedback {

    // This member is not documented.
    #[allow(missing_docs)]
    pub percentage: i32,

}



impl Default for RoarmTask_Feedback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_Feedback__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_Feedback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_Feedback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Feedback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Feedback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_Feedback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_Feedback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_Feedback where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_Feedback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_Feedback() }
  }
}


#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_FeedbackMessage() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_FeedbackMessage__init(msg: *mut RoarmTask_FeedbackMessage) -> bool;
    fn roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_FeedbackMessage>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_FeedbackMessage>);
    fn roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_FeedbackMessage>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_FeedbackMessage>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_FeedbackMessage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::super::action::rmw::RoarmTask_Feedback,

}



impl Default for RoarmTask_FeedbackMessage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_FeedbackMessage__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_FeedbackMessage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_FeedbackMessage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_FeedbackMessage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_FeedbackMessage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_FeedbackMessage where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_FeedbackMessage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_FeedbackMessage() }
  }
}




#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_SendGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_SendGoal_Request__init(msg: *mut RoarmTask_SendGoal_Request) -> bool;
    fn roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Request>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Request>);
    fn roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Request>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_SendGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::super::action::rmw::RoarmTask_Goal,

}



impl Default for RoarmTask_SendGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_SendGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_SendGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_SendGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_SendGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_SendGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_SendGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_SendGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_SendGoal_Request() }
  }
}


#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_SendGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_SendGoal_Response__init(msg: *mut RoarmTask_SendGoal_Response) -> bool;
    fn roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Response>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Response>);
    fn roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_SendGoal_Response>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_SendGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for RoarmTask_SendGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_SendGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_SendGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_SendGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_SendGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_SendGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_SendGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_SendGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_SendGoal_Response() }
  }
}


#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_GetResult_Request() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_GetResult_Request__init(msg: *mut RoarmTask_GetResult_Request) -> bool;
    fn roarm_msgs__action__RoarmTask_GetResult_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Request>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_GetResult_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Request>);
    fn roarm_msgs__action__RoarmTask_GetResult_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Request>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_GetResult_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,

}



impl Default for RoarmTask_GetResult_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_GetResult_Request__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_GetResult_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_GetResult_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_GetResult_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_GetResult_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_GetResult_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_GetResult_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_GetResult_Request where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_GetResult_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_GetResult_Request() }
  }
}


#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_GetResult_Response() -> *const std::ffi::c_void;
}

#[link(name = "roarm_msgs__rosidl_generator_c")]
extern "C" {
    fn roarm_msgs__action__RoarmTask_GetResult_Response__init(msg: *mut RoarmTask_GetResult_Response) -> bool;
    fn roarm_msgs__action__RoarmTask_GetResult_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Response>, size: usize) -> bool;
    fn roarm_msgs__action__RoarmTask_GetResult_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Response>);
    fn roarm_msgs__action__RoarmTask_GetResult_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<RoarmTask_GetResult_Response>) -> bool;
}

// Corresponds to roarm_msgs__action__RoarmTask_GetResult_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RoarmTask_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::super::action::rmw::RoarmTask_Result,

}



impl Default for RoarmTask_GetResult_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !roarm_msgs__action__RoarmTask_GetResult_Response__init(&mut msg as *mut _) {
        panic!("Call to roarm_msgs__action__RoarmTask_GetResult_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RoarmTask_GetResult_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_GetResult_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_GetResult_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { roarm_msgs__action__RoarmTask_GetResult_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RoarmTask_GetResult_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RoarmTask_GetResult_Response where Self: Sized {
  const TYPE_NAME: &'static str = "roarm_msgs/action/RoarmTask_GetResult_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__roarm_msgs__action__RoarmTask_GetResult_Response() }
  }
}






#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__roarm_msgs__action__RoarmTask_SendGoal() -> *const std::ffi::c_void;
}

// Corresponds to roarm_msgs__action__RoarmTask_SendGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct RoarmTask_SendGoal;

impl rosidl_runtime_rs::Service for RoarmTask_SendGoal {
    type Request = RoarmTask_SendGoal_Request;
    type Response = RoarmTask_SendGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__roarm_msgs__action__RoarmTask_SendGoal() }
    }
}




#[link(name = "roarm_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__roarm_msgs__action__RoarmTask_GetResult() -> *const std::ffi::c_void;
}

// Corresponds to roarm_msgs__action__RoarmTask_GetResult
#[allow(missing_docs, non_camel_case_types)]
pub struct RoarmTask_GetResult;

impl rosidl_runtime_rs::Service for RoarmTask_GetResult {
    type Request = RoarmTask_GetResult_Request;
    type Response = RoarmTask_GetResult_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__roarm_msgs__action__RoarmTask_GetResult() }
    }
}



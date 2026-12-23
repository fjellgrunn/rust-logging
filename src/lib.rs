//! Small, typed operation events for Fjell readers and stores.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Create,
    Read,
    Replace,
    Remove,
    Copy,
}
impl Operation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Read => "read",
            Self::Replace => "replace",
            Self::Remove => "remove",
            Self::Copy => "copy",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Requested,
    Success,
    NotFound,
    Duplicate,
    Conflict,
    Failed,
}
impl Outcome {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Success => "success",
            Self::NotFound => "not_found",
            Self::Duplicate => "duplicate",
            Self::Conflict => "conflict",
            Self::Failed => "failed",
        }
    }
}
/// Deliberately takes no free-form path, error, identifier or record.
pub fn emit(operation: Operation, outcome: Outcome) {
    log::debug!(target: "fjell.operations", "operation={} outcome={}", operation.label(), outcome.label());
}

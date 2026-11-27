//! In-process identity of a runtime's shared execution control.
use crate::ControlHandle;

impl ControlHandle {
    /// Whether two handles are clones of the same execution control.
    ///
    /// A matching session ID alone is insufficient: a later execution or a
    /// separately attached control must not inherit invocation capabilities.
    /// This comparison does not grant ownership or bypass cancellation checks.
    /// # Arguments
    /// `other` is the handle whose control allocation is compared with `self`.
    /// # Returns
    /// True only for handles sharing the same in-process control allocation.
    /// # Examples
    /// ```text
    /// handle.same_execution(&handle.clone()) => true
    /// handle.same_execution(&independently_created_handle) => false
    /// ```
    pub fn same_execution(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0)
    }
}

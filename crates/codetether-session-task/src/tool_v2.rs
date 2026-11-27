//! Explicit construction for clients that understand pending review results.
use crate::{Host, SessionTaskTool};

impl<H: Host> SessionTaskTool<H> {
    /// Construct a negotiated asynchronous-review tool, without enabling a host.
    ///
    /// The embedding must retain its owner and interpret typed completion
    /// independently of tool success. Host authority is required on every
    /// review operation. Submissions also require [`crate::with_review_submission`]
    /// with the original retry identity. The default catalog is unchanged.
    /// # Examples
    /// ```text
    /// let tool = SessionTaskTool::<ApplicationHost>::review_v2();
    /// // Invoke inside matching owner and submission scopes.
    /// ```
    pub fn review_v2() -> Self {
        let mut tool = Self::new();
        tool.review_v2 = true;
        tool
    }
}

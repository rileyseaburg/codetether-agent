use crate::JsonRpcError;

impl JsonRpcError {
    /// Create a parse error (`-32700`) without additional data.
    ///
    /// # Arguments
    /// * `msg` — Human-readable description, preserved verbatim.
    ///
    /// # Returns
    /// The parse error with no `data` payload.
    ///
    /// ```
    /// assert_eq!(codetether_mcp_protocol::JsonRpcError::parse_error("bad JSON").code, -32700);
    /// ```
    pub fn parse_error(msg: impl Into<String>) -> Self {
        Self {
            code: -32700,
            message: msg.into(),
            data: None,
        }
    }
    /// Create an invalid-request error (`-32600`) without additional data.
    ///
    /// # Arguments
    /// * `msg` — Human-readable description, preserved verbatim.
    ///
    /// # Returns
    /// The invalid-request error with no `data` payload.
    ///
    /// ```
    /// assert_eq!(codetether_mcp_protocol::JsonRpcError::invalid_request("bad").code, -32600);
    /// ```
    pub fn invalid_request(msg: impl Into<String>) -> Self {
        Self {
            code: -32600,
            message: msg.into(),
            data: None,
        }
    }
    /// Create a method-not-found error (`-32601`).
    ///
    /// # Arguments
    /// * `method` — Name appended to `Method not found: `.
    ///
    /// # Returns
    /// The method-not-found error with no `data` payload.
    ///
    /// ```
    /// assert_eq!(codetether_mcp_protocol::JsonRpcError::method_not_found("ping").message, "Method not found: ping");
    /// ```
    pub fn method_not_found(method: &str) -> Self {
        Self {
            code: -32601,
            message: format!("Method not found: {method}"),
            data: None,
        }
    }
    /// Create an invalid-parameters error (`-32602`) without additional data.
    ///
    /// # Arguments
    /// * `msg` — Human-readable description, preserved verbatim.
    ///
    /// # Returns
    /// The invalid-parameters error with no `data` payload.
    ///
    /// ```
    /// assert_eq!(codetether_mcp_protocol::JsonRpcError::invalid_params("bad").code, -32602);
    /// ```
    pub fn invalid_params(msg: impl Into<String>) -> Self {
        Self {
            code: -32602,
            message: msg.into(),
            data: None,
        }
    }
    /// Create an internal error (`-32603`) without additional data.
    ///
    /// # Arguments
    /// * `msg` — Human-readable description, preserved verbatim.
    ///
    /// # Returns
    /// The internal error with no `data` payload.
    pub fn internal_error(msg: impl Into<String>) -> Self {
        Self {
            code: -32603,
            message: msg.into(),
            data: None,
        }
    }
}

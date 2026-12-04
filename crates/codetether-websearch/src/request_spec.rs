//! Outbound HTTP request specification produced by search backends.

/// HTTP GET request target, optional headers, and response request-ID header.
pub(crate) struct RequestSpec {
    pub(crate) url: String,
    pub(crate) headers: Vec<(&'static str, String)>,
    pub(crate) id_header: Option<&'static str>,
}

impl RequestSpec {
    pub(crate) fn get(url: String) -> Self {
        Self {
            url,
            headers: Vec::new(),
            id_header: None,
        }
    }

    pub(crate) fn with_headers(mut self, headers: Vec<(&'static str, String)>) -> Self {
        self.headers = headers;
        self
    }

    pub(crate) fn with_id_header(mut self, header: &'static str) -> Self {
        self.id_header = Some(header);
        self
    }
}

use super::rotation_fresh::usable;
use super::{ImageClient, client::State, cookies::now, http, rotation};
use anyhow::{Result, anyhow, ensure};
use reqwest::{Url, header::SET_COOKIE};

impl ImageClient {
    pub(super) async fn refresh(&self, state: &mut State) -> Result<()> {
        if let Some(cache) = self.cache.load().filter(|_| state.rotated_at == 0) {
            state.updates = cache.cookies;
            state.rotated_at = cache.updated;
        }
        if usable(state.rotated_at, &state.updates, now()) {
            return Ok(());
        }
        let url = Url::parse(super::ROTATE).map_err(|_| anyhow!("image_url_invalid"))?;
        let value = state.base.header(&url, &state.updates);
        ensure!(
            value.split("; ").any(|v| v
                .strip_prefix("__Secure-1PSID=")
                .is_some_and(|v| !v.is_empty())),
            "cookie_refresh_missing_session"
        );
        let request = self
            .http
            .post(url)
            .header("Content-Type", "application/json")
            .header("Origin", "https://accounts.google.com")
            .body("[000,\"-0000000000000000000\"]");
        let response = http::send(http::cookie(request, value)?).await?;
        ensure!(response.status().as_u16() == 200, "cookie_refresh_rejected");
        let updates: Vec<_> = response
            .headers()
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|h| h.to_str().ok())
            .filter_map(rotation::from_header)
            .collect();
        let _ = http::body(response, 65536).await?;
        ensure!(
            updates
                .iter()
                .any(|v| v.name == "__Secure-1PSIDTS" && v.expires > now() && !v.value.is_empty()),
            "cookie_refresh_no_updates"
        );
        rotation::apply(&mut state.updates, updates);
        state.rotated_at = now();
        self.cache.save(state.rotated_at, &state.updates)
    }
}

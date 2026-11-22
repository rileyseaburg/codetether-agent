//! Restore process-wide test settings while holding the shared environment lock.
use super::Fixture;
impl Drop for Fixture {
    fn drop(&mut self) {
        codetether_config::Config::apply_process_access_mode_override(None);
        for (key, value) in &self.previous {
            unsafe {
                match value {
                    Some(value) => std::env::set_var(key, value),
                    None => std::env::remove_var(key),
                }
            }
        }
    }
}

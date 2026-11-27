//! Settings row dispatch and navigation without application state.
use codetether_settings_policy::{cycles::Cycle, panel, persistence::Preference};
use std::{
    future::Future,
    sync::Arc,
    task::{Context, Poll, Wake, Waker},
};

#[derive(Default)]
struct Host(Vec<usize>);
impl panel::Host for Host {
    async fn open_goal(&mut self) {
        self.0.push(0);
    }
    fn current(&self, _: Preference) -> bool {
        false
    }
    async fn set_preference(&mut self, preference: Preference, next: bool) {
        assert!(next);
        self.0.push(match preference {
            Preference::AutoApply => 1,
            Preference::Network => 2,
            Preference::Autocomplete => 3,
            Preference::Worktree => 4,
        });
    }
    async fn cycle_access(&mut self) {
        self.0.push(5);
    }
    async fn cycle_provider(&mut self, setting: Cycle) {
        self.0.push(match setting {
            Cycle::BedrockTier => 6,
            Cycle::BedrockEffort => 7,
            Cycle::CodexEffort => 8,
            Cycle::OpenRouterEffort => 9,
        });
    }
}
struct Noop;
impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
}

#[test]
fn goal_row_preserves_existing_actions_and_selection_bounds() {
    let mut host = Host::default();
    let waker = Waker::from(Arc::new(Noop));
    let mut context = Context::from_waker(&waker);
    for index in 0..=panel::COUNT {
        assert!(matches!(
            std::pin::pin!(panel::toggle(&mut host, index)).poll(&mut context),
            Poll::Ready(())
        ));
    }
    assert_eq!(host.0, (0..10).collect::<Vec<_>>());
    let mut selected = 0;
    panel::select_previous(&mut selected);
    assert_eq!(selected, 0);
    for _ in 0..20 {
        panel::select_next(&mut selected);
    }
    assert_eq!(selected, 9);
}

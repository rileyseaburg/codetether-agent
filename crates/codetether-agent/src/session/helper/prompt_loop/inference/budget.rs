//! Account for protocol overhead and generation before packing source and history.
#[derive(Clone, Copy, Debug)]
pub(super) struct Budget {
    pub input: usize,
    pub output: usize,
}

impl Budget {
    pub(super) fn new(window: usize, requested: usize, pressure: bool) -> Self {
        let output = requested.min(window / 4).max(1);
        let available = window.saturating_sub(output.saturating_add(2048));
        let input = available.saturating_mul(if pressure { 65 } else { 90 }) / 100;
        Self { input, output }
    }
}

#[test]
fn reserve_generation_before_history() {
    let normal = Budget::new(32768, 64000, false);
    assert_eq!((normal.input, normal.output), (20275, 8192));
    let small = Budget::new(8192, 1024, true);
    assert_eq!(small.output, 1024);
    assert!(small.input < Budget::new(8192, 1024, false).input);
    assert_eq!(Budget::new(1024, 2048, false).input, 0);
}

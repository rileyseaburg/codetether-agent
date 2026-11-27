use super::support::*;
use codetether_goal_core::SessionTaskStatus;

#[test]
fn forged_pass_mutations_are_ignored_by_replay() {
    let (state, job) = running();
    let valid = passed(&state, &job);
    for mutation in 0..9 {
        let mut forged = valid.clone();
        match mutation {
            0 => forged.request.evidence.push('!'),
            1 => forged.descriptor_digest.push('!'),
            2 => forged.lease_generation += 1,
            3 => forged.input_digest = Some("changed".into()),
            4 => forged.report = None,
            5 => forged.verifier = Some("other".into()),
            6 => forged.attempt += 1,
            7 => forged.updated_at_ms = 1000,
            8 => forged.requested_at_ms += 1,
            _ => unreachable!(),
        }
        let mut current = state.clone();
        apply(&mut current, &forged);
        assert_eq!(current.reviews[&job.id], job);
        assert_ne!(current.tasks["task"].status, SessionTaskStatus::Done);
    }
}

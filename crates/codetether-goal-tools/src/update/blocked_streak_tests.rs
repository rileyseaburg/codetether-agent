use super::*;

#[test]
fn only_fresh_consecutive_observations_count() {
    let mut record = VerdictRecord::new("g", "blocked_observation", false, "runtime", "{}");
    record.evidence = Some("probe one".into());
    let prior = || {
        Some((
            &record,
            Observation {
                epoch: 4,
                turn: 9,
                blocker: "service".into(),
                streak: 2,
            },
        ))
    };
    assert!(next(prior(), 4, 9, "service", "new wording").is_err());
    assert!(next(prior(), 4, 10, "service", "probe one").is_err());
    assert_eq!(next(prior(), 4, 10, "service", "probe two"), Ok(3));
    assert_eq!(next(prior(), 4, 11, "service", "probe two"), Ok(1));
    assert_eq!(
        next(prior(), 4, 10, "different blocker", "probe two"),
        Ok(1)
    );
    assert_eq!(next(prior(), 5, 10, "service", "probe two"), Ok(1));
}

#[test]
fn observations_cannot_exhaust_the_verifier_rejection_budget() {
    let records = vec![VerdictRecord::new("g", "blocked_observation", false, "runtime", "{}"); 10];
    assert_eq!(
        codetether_goal_verification::attempt_cap::rejections_since_reset(&records, "g"),
        0
    );
}

//! Require explicit classification, external evidence, and full requirement coverage.
pub(super) fn valid(report: &str, count: usize) -> bool {
    let mut real = false;
    let mut classification = None;
    let mut coverage = std::collections::HashSet::new();
    for line in report.lines().map(str::trim) {
        let fields: Vec<_> = line.split('—').map(str::trim).collect();
        if fields[0] == "CLASSIFICATION" {
            if classification.is_some() {
                return false;
            }
            classification = fields.get(1).copied();
        }
        if matches!(fields[0], "OPEN" | "WORKAROUND") {
            return false;
        }
        if fields.len() >= 3 && fields[1..].iter().all(|s| !s.is_empty()) {
            if fields[0] == "REAL" {
                real = true;
            }
            if fields[0] == "COVERED" {
                if let Ok(index) = fields[1].parse::<usize>() {
                    coverage.insert(index);
                }
            }
        }
    }

    if !matches!(
        classification,
        Some("external_outage" | "unavailable_dependency")
    ) || !real
        || !(1..=count).all(|i| coverage.contains(&i))
    {
        return false;
    }
    true
}

//! Conservative scope hints: quoted code and diffs are never deliverables.
pub(super) fn parse(text: &str) -> Vec<String> {
    if text.starts_with("Continue working toward the active thread goal.")
        || text.starts_with("Continue this live CodeTether run from its structured checkpoint.")
        || text
            .lines()
            .any(|line| line.starts_with("diff --git ") || line.starts_with("@@ "))
    {
        return Vec::new();
    }
    let mut fence = None;
    let mut items = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with("```") || line.starts_with("~~~") {
            let marker = &line[..3];
            if fence == Some(marker) {
                fence = None;
            } else if fence.is_none() {
                fence = Some(marker);
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let item = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| {
                let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
                (rest.len() != line.len())
                    .then(|| rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")))
                    .flatten()
            });
        if let Some(item) = item.map(str::trim).filter(|item| !item.is_empty()) {
            items.push(item.to_string());
        }
    }
    items
}

//! Forgejo pull-request creation for completed board tasks.
use crate::task_config::board_context::BoardTaskContext;
use serde_json::{Value, json};

/// Build the Forgejo PR request when ticket repository and branch are present.
/// # Examples
/// ```
/// use codetether_a2a_worker_core::task_config::board_context::BoardTaskContext;
/// let t = BoardTaskContext { board_id:"b".into(), ticket_id:"t".into(), ticket_key:"T-1".into(), claim_epoch:1,
///     claim_role:"worker".into(), forgejo_repository:Some("o/r".into()), forgejo_branch:Some("topic".into()), forgejo_pr_number:None };
/// assert_eq!(t.pr_trailers(), "Ticket: T-1\nCodeTether-Ticket-ID: t");
/// ```
pub fn build_pr_payload(
    ctx: &BoardTaskContext,
    title: &str,
    summary: &str,
    base: &str,
) -> Option<Value> {
    let (repo, branch) = (
        ctx.forgejo_repository.as_deref()?,
        ctx.forgejo_branch.as_deref()?,
    );
    let mut parts = repo.split('/');
    if parts.next()?.is_empty()
        || parts.next()?.is_empty()
        || parts.next().is_some()
        || branch.is_empty()
        || branch.chars().any(char::is_whitespace)
    {
        return None;
    }
    Some(
        json!({"title":format!("{}: {}",ctx.ticket_key,title.trim()),"head":branch,"base":base,
        "body":format!("{}\n\n{}",summary.trim(),ctx.pr_trailers())}),
    )
}

/// Create a PR after publication; returns its URL, or `None` when unavailable.
/// # Examples
/// ```no_run
/// # async fn example(c: &codetether_a2a_worker_core::task_config::board_context::BoardTaskContext) {
/// let _url = codetether_a2a_worker_core::finalization::board_pr::ensure_pr_after_push(c, "Title", "Summary").await;
/// # }
/// ```
pub async fn ensure_pr_after_push(
    ctx: &BoardTaskContext,
    title: &str,
    summary: &str,
) -> Option<String> {
    let url = std::env::var("FORGEJO_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())?;
    let token = std::env::var("FORGEJO_TOKEN")
        .ok()
        .filter(|s| !s.is_empty())?;
    let repo = ctx.forgejo_repository.clone()?;
    let branch = ctx.forgejo_branch.clone()?;
    let body = build_pr_payload(
        ctx,
        title,
        summary,
        &std::env::var("FORGEJO_BASE_BRANCH").unwrap_or_else(|_| "main".into()),
    )?;
    tokio::task::spawn_blocking(move || {
        let endpoint = format!("{}/api/v1/repos/{repo}/pulls", url.trim_end_matches('/'));
        let post = call(&endpoint, &token, Some(body.to_string()))?;
        if post.1 == 409 {
            let list = call(&format!("{endpoint}?state=open"), &token, None)?;
            return serde_json::from_str::<Value>(&list.0)
                .ok()?
                .as_array()?
                .iter()
                .find(|p| p["head"]["ref"] == branch)
                .and_then(|p| p["html_url"].as_str())
                .map(str::to_owned);
        }
        if !(200..300).contains(&post.1) {
            return None;
        }
        serde_json::from_str::<Value>(&post.0)
            .ok()?
            .get("html_url")?
            .as_str()
            .map(str::to_owned)
    })
    .await
    .ok()
    .flatten()
}

fn call(url: &str, token: &str, body: Option<String>) -> Option<(String, u16)> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let quote = |s: &str| serde_json::to_string(s).ok();
    let mut config = format!(
        "silent\nshow-error\nwrite-out = {}\nheader = {}\nheader = {}\nurl = {}\n",
        quote("\\n%{http_code}")?,
        quote(&format!("Authorization: token {token}"))?,
        quote("Content-Type: application/json")?,
        quote(url)?
    );
    if let Some(body) = body {
        config.push_str("request = \"POST\"\ndata = ");
        config.push_str(&quote(&body)?);
        config.push('\n');
    }
    let mut child = Command::new("curl")
        .arg("--config")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(config.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let (data, code) = text.rsplit_once('\n')?;
    Some((data.to_owned(), code.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx(repo: Option<&str>, branch: Option<&str>) -> BoardTaskContext {
        BoardTaskContext {
            board_id: "b".into(),
            ticket_id: "id".into(),
            ticket_key: "T-1".into(),
            claim_epoch: 1,
            claim_role: "worker".into(),
            forgejo_repository: repo.map(str::to_owned),
            forgejo_branch: branch.map(str::to_owned),
            forgejo_pr_number: None,
        }
    }
    #[test]
    fn payload_and_missing_fields() {
        let p = build_pr_payload(
            &ctx(Some("org/repo"), Some("topic")),
            " Fix ",
            " Done ",
            "main",
        )
        .unwrap();
        assert_eq!(p["title"], "T-1: Fix");
        assert_eq!(p["head"], "topic");
        assert_eq!(p["base"], "main");
        assert!(
            p["body"]
                .as_str()
                .unwrap()
                .contains("Ticket: T-1\nCodeTether-Ticket-ID: id")
        );
        assert!(build_pr_payload(&ctx(None, Some("topic")), "x", "y", "main").is_none());
        assert!(build_pr_payload(&ctx(Some("org/repo"), None), "x", "y", "main").is_none());
    }
}

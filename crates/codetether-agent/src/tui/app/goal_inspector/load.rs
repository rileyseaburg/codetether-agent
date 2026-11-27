//! Read-only snapshot loading; failed reads never enable status mutation.
use super::Panel;
use crate::{session::tasks::runtime::answer_review, tui::app::state::App};

pub(crate) async fn open(app: &mut App, session: &str) {
    let mut panel = Panel {
        session: session.into(),
        goal: None,
        text: String::new(),
        scroll: 0,
        pending: None,
        notice: String::new(),
        correction: None,
    };
    match answer_review::read(session) {
        Ok(state) => {
            panel.goal = state.goal;
            if let Some(goal) = &panel.goal {
                panel.text = format!(
                    "Status: {}\nGoal: {}\nUpdated: {}\n\n{}\n\nRequirements:\n{}\n\nForbidden:\n{}\n\nBudget: {:?}; used: {} tokens\n",
                    goal.status.as_str(),
                    goal.id,
                    goal.last_updated_at,
                    goal.objective,
                    goal.success_criteria.join("\n"),
                    goal.forbidden.join("\n"),
                    goal.token_budget,
                    goal.tokens_used
                );
                if state.answer_review.is_some() {
                    panel
                        .text
                        .push_str("Answer review is active; Resume will not dismiss it.\n");
                }
                match codetether_native_goal_tools::verdict_log::read(session).await {
                    Ok(records) => panel.text.push_str(&super::evidence::text(goal, &records)),
                    Err(error) => panel
                        .text
                        .push_str(&format!("\nCannot read verdict journal: {error}")),
                }
            } else {
                panel.text = "No goal is stored for this session.".into();
            }
        }
        Err(error) => panel.text = format!("Cannot read goal: {error}"),
    }
    app.goal_inspector = Some(panel);
    app.state.needs_redraw = true;
}

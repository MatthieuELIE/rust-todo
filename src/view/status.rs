use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::style::{mode_block, words};
use super::toast::toast_span;
use crate::editor::Mode;
use crate::tui::{App, Focus};

/// The name of the mode the status bar shows for `focus`.
pub(super) fn mode_name(focus: &Focus) -> &'static str {
    match focus {
        Focus::Search => "SEARCH",
        Focus::Popup(popup) if popup.picker.is_some() => "DATE",
        Focus::Popup(popup) => match popup.editor.mode {
            Mode::Insert => "INSERT",
            Mode::Normal => "NORMAL",
            Mode::Visual => "VISUAL",
        },
        Focus::Panel => "PANEL",
        Focus::List => "LIST",
        Focus::Help(_) => "HELP",
    }
}

/// The mode shown for `focus`: `HISTORY` in place of `LIST` in the History.
pub(super) fn status_mode(app: &App, focus: &Focus) -> &'static str {
    if app.in_history && matches!(focus, Focus::List) {
        return "HISTORY";
    }

    mode_name(focus)
}

/// Draws the status bar: mode block and active filters on the left, or the toast in their place, the keys of a command under way and `? help` on the right.
pub(super) fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;

    let mode = status_mode(app, &app.focus);

    let filters = filters_shown(app);

    let mut status = Line::from_iter([mode_block(theme, mode, true), " ".into()]);
    let mut right = Line::from_iter([app.pending().fg(theme.accent), " ".into()]);

    if !matches!(mode, "INSERT" | "SEARCH" | "HELP") {
        right.extend(["?".bold(), " help ".fg(theme.tertiary)]);
    }

    if let Some(toast) = app.toast.as_ref().filter(|_| !matches!(app.focus, Focus::Search)) {
        let room = (area.width as usize).saturating_sub(status.width() + right.width() + 1);
        status.push_span(toast_span(theme, app.icons, toast, room));
    } else {
        status.extend(words(theme, &filters, None));
    }

    frame.render_widget(Paragraph::new(status), area);
    frame.render_widget(Paragraph::new(right).right_aligned(), area);
}

/// The search being typed with its cursor, else the active filter and search.
fn filters_shown(app: &App) -> String {
    if matches!(app.focus, Focus::Search) {
        return format!("/{}▌", app.search);
    }

    let search = (!app.search.is_empty()).then(|| format!("/{}", app.search));

    [app.filter.clone(), search].into_iter().flatten().collect::<Vec<_>>().join("  ")
}

#[cfg(test)]
mod tests;

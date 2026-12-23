use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListState};

use super::style::{arrow, card, highlight, icon, tag_style};
use crate::theme::Theme;
use crate::tui::{App, DUE_NOW, Focus, SLEEPING, WAITING};

const PROJECTS_ICON: char = '\u{f07b}';
const CONTEXTS_ICON: char = '\u{f1fa}';
const ALL_TASKS_ICON: char = '\u{f0ca}';
const DUE_ICON: char = '\u{f073}';
const WAITING_ICON: char = '\u{f252}';
const SLEEPING_ICON: char = '\u{f186}';

/// Width of the filter panel's card, its borders included.
pub(super) const PANEL_WIDTH: u16 = 22;

/// Draws the filter panel's card in `area`, the active filter's row highlighted.
pub(super) fn draw_panel(frame: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let (entries, row) = panel(app);
    let focused = matches!(app.focus, Focus::Panel);
    let panel = List::new(entries).highlight_style(highlight(theme, focused)).block(card(theme, focused));
    frame.render_stateful_widget(panel, area, &mut ListState::default().with_selected(row));
}

/// Rows of the filter panel, entries under their section headers, and the row of the active filter when it is among them.
fn panel(app: &App) -> (Vec<Line<'static>>, Option<usize>) {
    let filters = app.filters();
    let active = app.filter_row(&filters);
    let (mut lines, mut row) = (Vec::new(), None);

    for (i, (term, count)) in filters.iter().enumerate() {
        let sigil = term.chars().next();
        let (header, header_icon) = section(sigil);

        if !header.is_empty() && filters[i - 1].0.chars().next() != sigil {
            lines.extend(section_header(app, header, header_icon));
        }

        let is_active = Some(i) == active;

        if is_active {
            row = Some(lines.len());
        }

        lines.push(entry(app, term, *count, is_active));
    }

    (lines, row)
}

/// Name and icon of the section a term opening with `sigil` falls under, empty for none.
fn section(sigil: Option<char>) -> (&'static str, char) {
    match sigil {
        Some('+') => ("PROJECTS", PROJECTS_ICON),
        Some('@') => ("CONTEXTS", CONTEXTS_ICON),
        _ => ("", ' '),
    }
}

/// The blank line and the named header opening a section.
fn section_header(app: &App, header: &str, header_icon: char) -> [Line<'static>; 2] {
    let indent = header_indent(app.icons);

    [
        Line::default(),
        Line::from(format!("{indent}{}{header}", icon(app.icons, header_icon)).fg(app.theme.secondary).bold()),
    ]
}

/// The indent of a section header, wider with icons.
fn header_indent(icons: bool) -> &'static str {
    if icons {
        return "  ";
    }

    " "
}

/// The row of the filter `term`: its marker, its icon and name, its `count`.
fn entry(app: &App, term: &str, count: usize, active: bool) -> Line<'static> {
    let theme = &app.theme;
    let name = Span::styled(format!("{:<13.13}", format!("{}{term}", entry_icon(app, term))), entry_style(app, term));

    Line::from_iter([marker(app, active), name, " ".into(), format!("{count:>3}").fg(theme.tertiary)])
}

/// The arrow of the active row, two spaces for the others.
fn marker(app: &App, active: bool) -> Span<'static> {
    if active {
        return arrow(&app.theme, matches!(app.focus, Focus::Panel));
    }

    "  ".into()
}

/// Style of the filter `term`, greyed in the history.
fn entry_style(app: &App, term: &str) -> Style {
    let style = kind_style(app, term);

    if app.in_history {
        return style.fg(app.theme.secondary);
    }

    style
}

/// Style of the filter `term` by its kind, before the history greys it.
fn kind_style(app: &App, term: &str) -> Style {
    let theme = &app.theme;

    if term == DUE_NOW {
        return Style::new().bold().fg(due_now_color(theme, has_late_task(app)));
    }

    if section(term.chars().next()).0.is_empty() {
        return Style::new().bold();
    }

    tag_style(theme, term)
}

/// Whether a task the `Due` entry shows is overdue.
fn has_late_task(app: &App) -> bool {
    app.today
        .previous_day()
        .is_some_and(|eve| app.todos.iter().any(|todo| todo.is_due_now(app.today) && todo.is_due(eve)))
}

/// The colour of the due filter, alert when a task is late.
fn due_now_color(theme: &Theme, late: bool) -> Color {
    if late {
        return theme.alert;
    }

    theme.due_today
}

/// The icon of the filter `term`, empty for a project or a context.
fn entry_icon(app: &App, term: &str) -> String {
    match term {
        "All tasks" => icon(app.icons, ALL_TASKS_ICON),
        DUE_NOW => icon(app.icons, DUE_ICON),
        WAITING => icon(app.icons, WAITING_ICON),
        SLEEPING => icon(app.icons, SLEEPING_ICON),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListState, Paragraph};
use time::Date;

use super::style::{arrow, badge, card, highlight, is_late, priority, words};
use crate::theme::Theme;
use crate::todo::{DUE, Todo};
use crate::tui::{App, Focus, Group, Shown};

/// Fewest columns of a list card, borders included, that keep the creation date on a pending row.
const ROW_DATE_MIN_CARD_WIDTH: u16 = 64;

/// Fewest columns of a list card, borders included, that keep the priority badge on a pending row.
const ROW_BADGE_MIN_CARD_WIDTH: u16 = 53;

/// Draws the tasks on screen under their group headers, or says there is none; `scroll` keeps the offset between frames.
pub(super) fn draw_list(frame: &mut Frame, app: &App, area: Rect, scroll: &mut ListState) {
    let theme = &app.theme;
    let focused = matches!(app.focus, Focus::List | Focus::Search);
    let columns = Columns {
        date: area.width >= ROW_DATE_MIN_CARD_WIDTH,
        badge: area.width >= ROW_BADGE_MIN_CARD_WIDTH,
    };
    let block = card(theme, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let area = inner;
    let shown = app.shown();

    if shown.is_empty() {
        frame.render_widget(Paragraph::new(empty_message(app)).fg(theme.tertiary), area);

        return;
    }

    let arrow = arrow(theme, focused);
    let room = (area.width as usize).saturating_sub(arrow.width());
    let (lines, rows, cut) = list_lines(app, shown, room, columns);
    let list = List::new(lines)
        .highlight_symbol(arrow)
        .highlight_style(highlight(theme, focused))
        .scroll_padding(1);
    scroll.select(rows.get(app.cursor).copied());
    frame.render_stateful_widget(list, area, scroll);
    end_cut_rows(frame, area, scroll.offset(), &cut);
}

/// What the list says when no task is on screen.
fn empty_message(app: &App) -> &'static str {
    if !app.search.is_empty() || app.filter.is_some() {
        return "no matching task";
    }

    if app.in_history {
        return "nothing done";
    }

    "nothing to do, o adds a task"
}

/// The list's lines, a blank one before each header but the first; with the indexes of the lines the cursor can stand on, and of the task lines wider than `room`.
fn list_lines(app: &App, shown: Vec<Shown>, room: usize, columns: Columns) -> (Vec<Line<'static>>, Vec<usize>, Vec<usize>) {
    let theme = &app.theme;
    let (mut lines, mut rows, mut cut) = (Vec::new(), Vec::new(), Vec::new());

    for shown in shown {
        if matches!(shown, Shown::Header(..)) && !lines.is_empty() {
            lines.push(Line::default());
        }

        if !matches!(shown, Shown::Header(_, _, false)) {
            rows.push(lines.len());
        }

        let line = match shown {
            Shown::Header(group, count, folded) => header(theme, group, count, folded, room),
            Shown::Task(number, todo) if app.in_history => Line::from(self::number(number) + &todo.shown_line()).fg(theme.secondary),
            Shown::Task(number, todo) => row(theme, number, todo, app.today, columns),
        };
        if matches!(shown, Shown::Task(..)) && line.width() > room {
            cut.push(lines.len());
        }

        lines.push(line);
    }

    (lines, rows, cut)
}

/// Ends with `…` each row of the list drawn in `area` whose index in `cut` was clipped, `offset` being the index of the first row drawn; a wide character under the cell before is blanked, since the terminal would draw it over the `…`.
fn end_cut_rows(frame: &mut Frame, area: Rect, offset: usize, cut: &[usize]) {
    for index in cut.iter().filter(|index| **index >= offset && **index - offset < area.height as usize) {
        let y = area.y + (index - offset) as u16;
        let before = &mut frame.buffer_mut()[(area.right().saturating_sub(2), y)];

        if Span::raw(before.symbol()).width() > 1 {
            before.set_symbol(" ");
        }

        frame.buffer_mut()[(area.right() - 1, y)].set_symbol("…");
    }
}

/// Rows the list's lines take inside its card: a task or header each, a blank line before each header but the first.
pub(super) fn lines_height(app: &App) -> u16 {
    let shown = app.shown();
    let blanks = shown.iter().skip(1).filter(|shown| matches!(shown, Shown::Header(..))).count();

    (shown.len() + blanks) as u16
}

/// The number column in front of a listed task.
pub fn number(number: usize) -> String {
    format!("{number:>3}  ")
}

/// A listed task: its number then its todo.txt line, the priority as a badge, a late due date in bold, due dates against `today`, struck through when done.
pub fn line(theme: &Theme, number: usize, todo: &Todo, today: Date) -> Line<'static> {
    row(theme, number, todo, today, Columns { date: true, badge: true })
}

/// Which optional columns of a pending row are shown.
#[derive(Clone, Copy)]
struct Columns {
    date: bool,
    badge: bool,
}

/// A listed task as `line` builds it, without the columns `columns` leaves out.
fn row(theme: &Theme, number: usize, todo: &Todo, today: Date, columns: Columns) -> Line<'static> {
    let number = self::number(number);
    if todo.done {
        return Line::from_iter([number.into(), todo.shown_line().fg(theme.tertiary).crossed_out()]);
    }

    let mut spans = vec![Span::raw(number)];

    if columns.badge
        && let Some(letter) = todo.priority
    {
        spans.extend([badge(theme, letter), " ".into()]);
    }
    if columns.date
        && let Some(created) = todo.created
    {
        spans.extend([created.to_string().fg(theme.tertiary), " ".into()]);
    }
    spans.extend(words(theme, &todo.description, Some(today)).into_iter().map(|span| {
        let late = span.content.strip_prefix(DUE).is_some_and(|value| is_late(value, today));
        if late {
            span.bold()
        } else {
            span
        }
    }));
    Line::from(spans)
}

/// Header of a group of the list: its count, its title, then a rule filling `width`, ended by ` ▸` when the group is folded.
fn header(theme: &Theme, group: Group, count: usize, folded: bool, width: usize) -> Line<'static> {
    let (title, style) = match group {
        Group::Priority(letter) => (format!("PRIORITY {letter}"), Style::new().bold().fg(priority(theme, letter))),
        Group::Unprioritised => ("NO PRIORITY".to_string(), Style::new().bold().fg(theme.secondary)),
    };

    let count = format!(" ({count})");
    let end = fold_mark(folded);
    let rule = "─".repeat(width.saturating_sub(count.len() + title.len() + 4 + end.chars().count()));
    Line::from_iter([
        count.fg(theme.tertiary),
        "  ".into(),
        Span::styled(title, style),
        "  ".into(),
        rule.fg(theme.structure),
        end.into(),
    ])
}

fn fold_mark(folded: bool) -> &'static str {
    if folded {
        return " ▸";
    }

    ""
}

#[cfg(test)]
mod tests;

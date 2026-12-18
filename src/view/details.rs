use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use time::Date;

use super::style::{badge, card, due_style, icon, is_late, words};
use crate::theme::Theme;
use crate::todo::{DUE, Todo};

const DETAILS_ICON: char = '\u{f05a}';

/// Height of the detail card under the list when its text fits one line: its borders and five rows; `Text` wraps and the card grows with it.
pub(super) const DETAILS_HEIGHT: u16 = 7;

/// Height of the detail card for `todo` in a list `width` wide: `DETAILS_HEIGHT` plus the rows its text wraps onto, at most `spare`.
pub(super) fn details_height(theme: &Theme, todo: Option<&Todo>, width: u16, spare: u16, today: Date) -> u16 {
    let text_width = width.saturating_sub(2 + label(theme, "Text").width() as u16);
    let text_rows = todo.map_or(1, |todo| {
        text_of(theme, todo, (!todo.done).then_some(today)).line_count(text_width) as u16
    });
    DETAILS_HEIGHT + text_rows.saturating_sub(1).min(spare)
}

/// Draws the detail zone: a ` DETAILS ` rule, then the priority or completion, text, dates, projects, contexts and key:values of `todo`, the text wrapping under its value over the rows `area` leaves it, any cut row ended by `…`.
pub(super) fn draw_details(frame: &mut Frame, theme: &Theme, icons: bool, todo: Option<&Todo>, area: Rect, today: Date) {
    let block = card(theme, false).title(format!(" {}DETAILS ", icon(icons, DETAILS_ICON)).fg(theme.secondary).bold());
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let Some(todo) = todo else {
        return;
    };
    let [first_row, text_row, dates_row, tags_row, key_values_row] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    let [created_area, due_area] = Layout::horizontal([Constraint::Fill(1); 2]).areas(dates_row);
    let [projects_area, contexts_area] = Layout::horizontal([Constraint::Fill(1); 2]).areas(tags_row);
    let today = (!todo.done).then_some(today);
    let key_values = key_values(todo);

    draw_first_row(frame, theme, todo, first_row);
    draw_text(frame, theme, text_of(theme, todo, today), text_row);
    detail(frame, theme, "Created", date_spans(todo.created), created_area);

    if let Some(due) = due_span(theme, &key_values, today) {
        detail(frame, theme, "Due", vec![due], due_area);
    }

    detail(frame, theme, "Projects", tag_spans(theme, '+', todo.projects(), today), projects_area);
    detail(frame, theme, "Contexts", tag_spans(theme, '@', todo.contexts(), today), contexts_area);
    draw_cut(frame, others_line(theme, &key_values), key_values_row);
}

/// Draws the completion date of a done `todo`, else its priority when it has one.
fn draw_first_row(frame: &mut Frame, theme: &Theme, todo: &Todo, area: Rect) {
    if todo.done {
        detail(frame, theme, "Done", date_spans(todo.completed), area);
        return;
    }

    if let Some(letter) = todo.priority {
        detail(frame, theme, "Priority", vec![badge(theme, letter)], area);
    }
}

/// The `date` as a span, none without one.
fn date_spans(date: Option<Date>) -> Vec<Span<'static>> {
    date.map(|date| date.to_string().into()).into_iter().collect()
}

/// The `names` prefixed by `sigil`, styled as words of a task.
fn tag_spans(theme: &Theme, sigil: char, names: Vec<&str>, today: Option<Date>) -> Vec<Span<'static>> {
    words(
        theme,
        &names.iter().map(|name| format!("{sigil}{name}")).collect::<Vec<_>>().join(" "),
        today,
    )
}

/// The key:value words of the description of `todo`.
fn key_values(todo: &Todo) -> Vec<&str> {
    todo.description.split_whitespace().filter(|word| Todo::is_key_value(word)).collect()
}

/// The value of the `due:` word among `key_values`, styled by its date, bold when late.
fn due_span(theme: &Theme, key_values: &[&str], today: Option<Date>) -> Option<Span<'static>> {
    let value = key_values.iter().find_map(|word| word.strip_prefix(DUE))?;
    let span = Span::styled(value.to_string(), due_style(theme, value, today).unwrap_or_default());

    if today.is_some_and(|today| is_late(value, today)) {
        return Some(span.bold());
    }

    Some(span)
}

/// The key:values of `key_values` but the due, two spaces apart.
fn others_line(theme: &Theme, key_values: &[&str]) -> Line<'static> {
    let mut others = Line::from(" ");

    for (i, word) in key_values.iter().filter(|word| !word.starts_with(DUE)).enumerate() {
        let (key, value) = word.split_once(':').unwrap_or_default();
        others.extend([separator(i).into(), format!("{key}:").fg(theme.tertiary), value.to_string().into()]);
    }

    others
}

/// The gap before the `i`th key:value.
fn separator(i: usize) -> &'static str {
    if i > 0 {
        return "  ";
    }

    ""
}

/// Draws a row of the detail zone, its `label` dimmed then its `value`.
fn detail(frame: &mut Frame, theme: &Theme, label: &str, value: Vec<Span<'static>>, area: Rect) {
    let mut line = Line::from(self::label(theme, label));
    line.extend(value);
    draw_cut(frame, line, area);
}

/// The dimmed label of a row of the detail zone, padded to the column the values start at.
fn label(theme: &Theme, label: &str) -> Span<'static> {
    format!(" {label:<10}").fg(theme.label)
}

/// The words of the text of `todo`, wrapped like the popup's field.
fn text_of(theme: &Theme, todo: &Todo, today: Option<Date>) -> Paragraph<'static> {
    Paragraph::new(Line::from(words(theme, todo.text(), today))).wrap(Wrap { trim: false })
}

/// Draws the `Text` row: its label, then `text` beside it, the lines after the first aligned under the value; `…` ends the last row when `text` is cut.
fn draw_text(frame: &mut Frame, theme: &Theme, text: Paragraph, area: Rect) {
    let label = label(theme, "Text");
    let [label_area, value_area] = Layout::horizontal([Constraint::Length(label.width() as u16), Constraint::Fill(1)]).areas(area);
    frame.render_widget(label, label_area);
    let cut = text.line_count(value_area.width) > value_area.height as usize;
    frame.render_widget(text, value_area);

    if cut {
        frame.buffer_mut()[(value_area.right() - 1, value_area.bottom() - 1)].set_symbol("…");
    }
}

/// Draws `line` in `area`, ended by `…` when it overflows.
fn draw_cut(frame: &mut Frame, line: Line, area: Rect) {
    let overflows = line.width() > area.width as usize;
    frame.render_widget(line, area);

    if overflows {
        frame.buffer_mut()[(area.right() - 1, area.y)].set_symbol("…");
    }
}

#[cfg(test)]
mod tests;

use std::cmp::Ordering;

use ratatui::Frame;
use ratatui::layout::{Constraint, Position, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, List, ListState, Padding, Paragraph, Wrap};
use time::Date;

use super::style::{floating, highlight, priority, tag_style, words};
use crate::editor::Editor;
use crate::theme::Theme;
use crate::todo::{Todo, parse_date};
use crate::tui::{App, Focus, Popup, SLEEPING, Target, WAITING};

/// Draws the popup centred in `bounds`, titled by the task edited or the term an add gets, the terminal's cursor read back from where the text wraps, with the tag's completions or the date picker.
pub(super) fn draw_popup(frame: &mut Frame, app: &App, popup: &Popup, bounds: Rect) {
    let focused = popup_focused(app, popup);
    let (field, area) = sized_field(app, popup, focused, bounds);
    frame.render_widget(Clear, area);
    frame.render_widget(field, area);
    let cursor = cursor_of(frame, area);
    clear_marks(frame, area);
    place_cursor(frame, cursor, focused);
    draw_tag_completions(frame, app, popup, cursor, bounds);
    draw_date_picker(frame, app, popup, cursor, bounds);
}

/// The popup's text field and the area it takes, centred in `bounds`.
fn sized_field<'a>(app: &App, popup: &Popup, focused: bool, bounds: Rect) -> (Paragraph<'a>, Rect) {
    let field = Paragraph::new(field(&app.theme, &popup.editor, app.today))
        .wrap(Wrap { trim: false })
        .block(floating(&app.theme, focused).title(title(app, popup)).padding(Padding::right(1)));
    let width = bounds.width * 4 / 5;
    let height = field.line_count(width.saturating_sub(3)) as u16;

    (field, bounds.centered(Constraint::Length(width), Constraint::Length(height)))
}

/// Puts the terminal's cursor at `cursor` when the popup holds the focus.
fn place_cursor(frame: &mut Frame, cursor: Option<Position>, focused: bool) {
    if let Some(cursor) = cursor
        && focused
    {
        frame.set_cursor_position(cursor);
    }
}

/// Whether the popup holds the focus: no date picker over it and no help.
fn popup_focused(app: &App, popup: &Popup) -> bool {
    popup.picker.is_none() && !matches!(app.focus, Focus::Help(_))
}

/// The popup's title: the task edited, or the term an add gets.
fn title(app: &App, popup: &Popup) -> Line<'static> {
    match (&popup.target, app.filter.as_deref()) {
        (Target::Edit(number), _) => Line::from(format!(" EDIT {number} ")),
        (Target::Add, Some(term)) if term != WAITING && term != SLEEPING => {
            Line::from_iter([" ADD (".into(), Span::styled(term.to_string(), tag_style(&app.theme, term)), ") ".into()])
        }
        (Target::Add, _) => Line::from(" ADD "),
    }
}

/// The last cell of `area` carrying `mark`.
fn marked(frame: &mut Frame, area: Rect, mark: Modifier) -> Option<Position> {
    area.positions().filter(|&cell| frame.buffer_mut()[cell].modifier.contains(mark)).last()
}

/// Where the cursor goes: the cell marked blinking, else the one after the last hidden.
fn cursor_of(frame: &mut Frame, area: Rect) -> Option<Position> {
    let after = marked(frame, area, Modifier::HIDDEN).map(|cell| {
        let width = Span::raw(frame.buffer_mut()[cell].symbol()).width() as u16;
        Position::new(cell.x + width, cell.y)
    });

    marked(frame, area, Modifier::RAPID_BLINK).or(after)
}

/// Removes the marks `field` set on the cells of `area`.
fn clear_marks(frame: &mut Frame, area: Rect) {
    for cell in area.positions() {
        frame.buffer_mut()[cell].modifier.remove(Modifier::RAPID_BLINK | Modifier::HIDDEN);
    }
}

/// Draws the completions of the tag being typed under `cursor`.
fn draw_tag_completions(frame: &mut Frame, app: &App, popup: &Popup, cursor: Option<Position>, bounds: Rect) {
    let (Some(tag), Some(cursor)) = (popup.editor.tag(), cursor) else {
        return;
    };

    let (names, selected) = app.completions();
    let start = Position::new(cursor.x.saturating_sub(tag.chars().count() as u16), cursor.y);
    draw_completions(frame, &app.theme, &names, selected, start, bounds);
}

/// Draws the date picker under the date key being typed at `cursor`.
fn draw_date_picker(frame: &mut Frame, app: &App, popup: &Popup, cursor: Option<Position>, bounds: Rect) {
    let (Some(date), Some(cursor), Some(key)) = (popup.picker, cursor, popup.editor.date_key()) else {
        return;
    };

    let word = Position::new(cursor.x.saturating_sub(key.len() as u16), cursor.y);
    draw_picker(frame, &app.theme, date, app.today, word, bounds);
}

/// Draws the date picker under the word at `word`: `date`'s month from Monday, `date` in the accent, `today` yellow, past days greyed.
fn draw_picker(frame: &mut Frame, theme: &Theme, date: Date, today: Date, word: Position, bounds: Rect) {
    let first = date.replace_day(1).expect("every month has a first day");
    let offset = first.weekday().number_days_from_monday();
    let mut lines = vec![Line::from("Mo Tu We Th Fr Sa Su".fg(theme.tertiary))];
    let mut week = Line::from("   ".repeat(offset.into()));

    for day in 1..=date.month().length(date.year()) {
        let style = match first.replace_day(day).map(|shown| shown.cmp(&today)) {
            _ if day == date.day() => Style::new().bold().fg(theme.accent).bg(theme.selected),
            Ok(Ordering::Less) => Style::new().fg(theme.tertiary),
            Ok(Ordering::Equal) => Style::new().fg(theme.due_today),
            _ => Style::new(),
        };

        week.push_span(Span::styled(format!("{day:>2}"), style));

        if (offset + day).is_multiple_of(7) {
            lines.push(std::mem::take(&mut week));
        } else {
            week.push_span(" ");
        }
    }
    if !week.spans.is_empty() {
        lines.push(week);
    }

    let title = format!(" {} {} ", date.month().to_string().to_uppercase(), date.year());
    let area = drop_down(word, 22, lines.len() as u16 + 2, bounds);
    frame.render_widget(Clear, area);
    frame.render_widget(Paragraph::new(lines).block(floating(theme, true).title(title)), area);
}

/// Draws the completion `names`, five rows at most, under the tag at `tag` or above it without room, `selected` highlighted.
fn draw_completions(frame: &mut Frame, theme: &Theme, names: &[(String, usize)], selected: usize, tag: Position, bounds: Rect) {
    if names.is_empty() {
        return;
    }

    let width = names.iter().map(|(name, _)| name.chars().count()).max().unwrap_or_default();
    let rows = names.iter().map(|(name, count)| {
        Line::from_iter([
            Span::styled(format!("{name:<width$}"), tag_style(theme, name)),
            format!(" {count:>3}").fg(theme.tertiary),
        ])
    });
    let area = drop_down(tag, width as u16 + 6, names.len().min(5) as u16 + 2, bounds);
    let list = List::new(rows)
        .highlight_style(highlight(theme, true).bold())
        .block(floating(theme, true));
    frame.render_widget(Clear, area);
    frame.render_stateful_widget(list, area, &mut ListState::default().with_selected(Some(selected)));
}

/// Area of `width` × `height` dropping down under the word at `word`, or above it without room, within `bounds`.
fn drop_down(word: Position, width: u16, height: u16, bounds: Rect) -> Rect {
    let y = drop_row(word, height, bounds);

    Rect::new(word.x.saturating_sub(1), y, width, height).intersection(bounds)
}

/// Top row of a drop-down of `height` rows: under the word, or above it when it would pass the bottom of `bounds`.
fn drop_row(word: Position, height: u16, bounds: Rect) -> u16 {
    if word.y + 1 + height <= bounds.bottom() {
        return word.y + 1;
    }

    word.y.saturating_sub(height)
}

/// The popup's text styled as a task is, one span per character, the one under the cursor, or a space past the end, marked, those before it hidden, the selection reversed.
fn field(theme: &Theme, editor: &Editor, today: Date) -> Line<'static> {
    let mut chars: Vec<Span<'static>> = typed(theme, &editor.text, today)
        .into_iter()
        .flat_map(|span| span.content.chars().map(|c| Span::styled(c.to_string(), span.style)).collect::<Vec<_>>())
        .collect();

    if editor.cursor >= chars.len() {
        chars.push(" ".into());
    }

    for selected in editor.selection().into_iter().flatten() {
        chars[selected].style = chars[selected].style.reversed();
    }

    chars[editor.cursor].style = chars[editor.cursor].style.rapid_blink();

    for before in &mut chars[..editor.cursor] {
        before.style = before.style.hidden();
    }
    Line::from(chars)
}

/// Words of a line being typed, the priority and dates before the description styled as in the list, then its words.
fn typed(theme: &Theme, text: &str, today: Date) -> Vec<Span<'static>> {
    let description = Todo::from_line(text).description;
    let head = &text[..text.len() - description.len()];
    let mut spans = Vec::new();

    for word in head.split_inclusive(' ') {
        let letter = word.trim_end().strip_prefix('(').and_then(|rest| rest.strip_suffix(')'));

        let style = match letter.and_then(|letter| letter.parse::<char>().ok()) {
            Some(letter) => Style::new().bold().fg(priority(theme, letter)),
            None if parse_date(word.trim_end()).is_some() => Style::new().fg(theme.tertiary),
            None => Style::new(),
        };

        spans.push(Span::styled(word.to_string(), style));
    }
    spans.extend(words(theme, &description, Some(today)));
    spans
}

#[cfg(test)]
mod tests;

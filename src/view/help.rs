use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Clear, Padding, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState};

use super::status::{mode_name, status_mode};
use super::style::{floating, mode_block};
use crate::theme::Theme;
use crate::tui::App;

/// Width of a column of keys: the longest line of `HELP`.
const COLUMN_WIDTH: u16 = 40;

/// Columns left between the two columns.
const COLUMN_GAP: u16 = 4;

/// Borders and padding on both sides of the box.
const BOX_MARGIN: u16 = 8;

/// Narrowest area that holds the two columns.
const TWO_COLUMNS_WIDTH: u16 = 2 * COLUMN_WIDTH + COLUMN_GAP + BOX_MARGIN;

/// Sections `LIST`, `PANEL` and `SEARCH` in the left column.
const LEFT_SECTIONS: usize = 3;

/// Tallest the help box grows, its borders and padding included.
const HELP_MAX_HEIGHT: u16 = 36;

/// Keys of every screen `?` can show, one section per mode under its name, one key per line, a key's alternatives separated by `/`.
pub const HELP: &str = "\
LIST
j/k/↓/↑      move
gg/G         top, bottom
Enter        edit
o            add
x            done: moves to done.txt
dd           delete
yy           copy the task
gx           open a key:value
p a…e        priority
p Space      no priority
u/Ctrl-r     undo, redo
zM/zR        fold, unfold all
za           fold, unfold group
/            search
D            due tasks
H            show, hide history
r            reopen, in the history
Tab          panel
Esc          drop filter and search
?            help; PANEL, NORMAL,
             VISUAL, DATE too
q            quit

PANEL
j/k          pick a filter
Esc          all tasks
Tab/Enter    back to the list

SEARCH
Enter        keep the search
Esc          clear the search

INSERT
Enter        save
Esc          normal mode
Ctrl-w       erase a word
Ctrl-u       erase to the start
Tab          complete +, @ or wait:
↓/↑/Ctrl-n/p pick a completion
due:/t:      pick a due, wake-up date

NORMAL
h/l/0/$      move
w/b/e        word
W/B/E        blank-separated word
f/F/t/T x    to, before a char
;/,          repeat, reverse
x/D/C        delete, to end, change
d/c + move   delete, change up to
dd/cc        delete, change the line
y + move     copy up to
yy           copy the line
iw/aw/iW/aW  after d/c/y: a word
i/a/I/A      insert
v            visual mode
u/Ctrl-r     undo, redo
p a…e        priority
p Space      no priority
Enter        save
Esc          cancel

VISUAL
h/l/0/$      move
w/b/e        word
W/B/E        blank-separated word
f/F/t/T x    to, before a char
;/,          repeat, reverse
y            copy the selection
Esc/v        normal mode
Enter        save

DATE
h/l/←/→      day
k/j/↑/↓      week
H/L          month
Enter/Esc    pick, close";

/// Draws the key help in a rounded box, centred in `area`: two columns of sections when the width allows, else one, scrolling when the height falls short, and tells the app how far it can scroll.
pub(super) fn draw_help(frame: &mut Frame, app: &App, scroll: u16, area: Rect) {
    let theme = &app.theme;
    let columns = columns(app, area.width);
    let lines = columns.iter().map(Vec::len).max().unwrap_or_default() as u16;
    let width = columns.len() as u16 * COLUMN_WIDTH + (columns.len() as u16 - 1) * COLUMN_GAP + BOX_MARGIN;
    let height = (lines + 4).min(HELP_MAX_HEIGHT).min(area.height);
    let area = area.centered(Constraint::Length(width), Constraint::Length(height));
    let max = lines.saturating_sub(height.saturating_sub(4));
    let block = floating(theme, true)
        .title(" HELP ")
        .title_bottom(Line::from(hint(max).fg(theme.tertiary)).right_aligned())
        .padding(Padding::new(3, 3, 1, 1));
    let inner = block.inner(area);
    app.help_max.set(max);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    draw_columns(frame, columns, inner, scroll.min(max));

    if max > 0 {
        draw_scrollbar(frame, theme, area, inner, max, scroll.min(max));
    }
}

/// The columns of lines of the help: two of sections when `width` holds them, else one.
fn columns(app: &App, width: u16) -> Vec<Vec<Line<'static>>> {
    let theme = &app.theme;
    let covered = mode_name(&app.under_help);
    let shown = status_mode(app, &app.under_help);
    let sections = sections();

    let mut groups = vec![sections.as_slice()];

    if width >= TWO_COLUMNS_WIDTH {
        let (left, right) = sections.split_at(LEFT_SECTIONS);
        groups = vec![left, right];
    }

    groups.into_iter().map(|group| column_lines(theme, group, covered, shown)).collect()
}

/// The hint under the box: `j/k scroll` when `max` leaves something to scroll.
fn hint(max: u16) -> &'static str {
    if max > 0 {
        return " j/k scroll · esc close ";
    }

    " esc close "
}

/// Draws each of `columns` in its slot of `inner`, scrolled by `scroll`.
fn draw_columns(frame: &mut Frame, columns: Vec<Vec<Line<'static>>>, inner: Rect, scroll: u16) {
    let slots = Layout::horizontal(vec![Constraint::Length(COLUMN_WIDTH); columns.len()])
        .spacing(COLUMN_GAP)
        .split(inner);

    for (column, slot) in columns.into_iter().zip(slots.iter()) {
        frame.render_widget(Paragraph::new(column).scroll((scroll, 0)), *slot);
    }
}

/// Draws the scrollbar on the right edge of the box `area`, its thumb at `scroll` of `max`.
fn draw_scrollbar(frame: &mut Frame, theme: &Theme, area: Rect, inner: Rect, max: u16, scroll: u16) {
    let bar = Rect::new(area.right().saturating_sub(3), inner.y, 1, inner.height);
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .track_symbol(Some("▐"))
        .thumb_symbol("▐")
        .begin_symbol(None)
        .end_symbol(None)
        .track_style(Style::new().fg(theme.separator))
        .thumb_style(Style::new().fg(theme.tertiary));
    let mut state = ScrollbarState::new(max as usize + 1)
        .viewport_content_length(inner.height as usize)
        .position(scroll as usize);
    frame.render_stateful_widget(scrollbar, bar, &mut state);
}

/// `HELP` cut into its sections, in order, each a name line then its key lines.
fn sections() -> Vec<&'static str> {
    HELP.split("\n\n").collect()
}

/// The lines of `sections` one under the other, a blank line between two sections, the one named `covered` lit and titled `shown`.
fn column_lines(theme: &Theme, sections: &[&'static str], covered: &str, shown: &str) -> Vec<Line<'static>> {
    let mut lines = Vec::new();

    for (i, section) in sections.iter().enumerate() {
        if i > 0 {
            lines.push(Line::default());
        }
        let (name, keys) = section.split_once('\n').unwrap_or((section, ""));
        lines.push(heading(theme, name, covered, shown));
        lines.extend(help_lines(theme, keys));
    }
    lines
}

/// The title of the section `name`: lit and reading `shown` when it is the `covered` one.
fn heading(theme: &Theme, name: &str, covered: &str, shown: &str) -> Line<'static> {
    let lit = name == covered;
    let mut title = name;

    if lit {
        title = shown;
    }

    Line::from(mode_block(theme, title, lit))
}

/// Key lines of the help: keys bold, the `/` between alternatives and actions greyed.
fn help_lines(theme: &Theme, text: &'static str) -> Vec<Line<'static>> {
    text.lines()
        .map(|line| {
            let (key, action) = line.split_at(line.char_indices().nth(13).map_or(line.len(), |(i, _)| i));
            let mut spans = Vec::new();

            for (i, alternative) in key_alternatives(key).into_iter().enumerate() {
                if i > 0 {
                    spans.push("/".fg(theme.separator));
                }
                spans.push(alternative.bold());
            }
            spans.push(action.fg(theme.tertiary));
            Line::from(spans)
        })
        .collect()
}

/// The keys `key` separates with `/`, or `key` whole when it is the `/` key itself.
fn key_alternatives(key: &str) -> Vec<&str> {
    if key.trim_end() == "/" {
        return vec![key];
    }

    key.split('/').collect()
}

#[cfg(test)]
mod tests;

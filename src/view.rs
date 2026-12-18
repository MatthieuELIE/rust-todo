use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{ListState, Paragraph, Wrap};

use crate::theme::Theme;
use crate::tui::{App, Focus};
use details::{DETAILS_HEIGHT, details_height, draw_details};
use help::draw_help;
use list::{draw_list, lines_height};
use panel::{PANEL_WIDTH, draw_panel};
use popup::draw_popup;
use status::draw_status;

/// Fewest terminal rows that show the detail card; on a lower screen the list takes the whole height.
const DETAILS_MIN_SCREEN_ROWS: u16 = 30;

/// Fewest terminal columns that show the filter panel beside the list; below, the list is alone.
const TWO_COLUMNS_MIN_WIDTH: u16 = 70;

/// Fewest terminal columns that show the list; below, a message replaces the screen.
const FLOOR_WIDTH: u16 = 40;

/// Fewest terminal rows that show the list; below, a message replaces the screen.
const FLOOR_ROWS: u16 = 10;

/// What the screen says below the floor size.
const TOO_SMALL_MESSAGE: &str = "terminal too small, 40x10 needed";

/// Draws the filter panel and the task list above the status bar, due dates against the day of `app`; `scroll` keeps the list's offset between frames.
pub fn draw(frame: &mut Frame, app: &App, scroll: &mut ListState) {
    let theme = &app.theme;

    if frame.area().width < FLOOR_WIDTH || frame.area().height < FLOOR_ROWS {
        frame.render_widget(Paragraph::new(TOO_SMALL_MESSAGE).wrap(Wrap { trim: true }), frame.area());
        fill_theme(frame, theme);
        return;
    }

    let [main_area, status_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());

    draw_main(frame, app, main_area, scroll);
    draw_status(frame, app, status_area);

    draw_overlays(frame, app, main_area);

    fill_theme(frame, theme);
}

/// Draws the popup or the help over the main area, the help over the popup it was opened from.
fn draw_overlays(frame: &mut Frame, app: &App, main_area: Rect) {
    let Focus::Help(scroll) = &app.focus else {
        draw_popup_of(frame, app, &app.focus, main_area);
        return;
    };

    draw_popup_of(frame, app, &app.under_help, main_area);
    draw_help(frame, app, *scroll, main_area);
}

/// Draws the popup `focus` holds, nothing when it holds another focus.
fn draw_popup_of(frame: &mut Frame, app: &App, focus: &Focus, main_area: Rect) {
    let Focus::Popup(popup) = focus else {
        return;
    };

    draw_popup(frame, app, popup, main_area);
}

/// Gives the cells that still have the terminal's colours the theme's.
fn fill_theme(frame: &mut Frame, theme: &Theme) {
    for cell in frame.buffer_mut().content.iter_mut() {
        if cell.bg == Color::Reset {
            cell.bg = theme.background;
        }
        if cell.fg == Color::Reset {
            cell.fg = theme.primary;
        }
    }
}

/// Draws the panel beside the tasks, or below `TWO_COLUMNS_MIN_WIDTH` only one of them: the panel when it has the focus, the tasks otherwise.
fn draw_main(frame: &mut Frame, app: &App, area: Rect, scroll: &mut ListState) {
    if frame.area().width >= TWO_COLUMNS_MIN_WIDTH {
        let [panel_area, tasks_area] = Layout::horizontal([Constraint::Length(PANEL_WIDTH), Constraint::Fill(1)])
            .spacing(1)
            .areas(area);
        draw_panel(frame, app, panel_area);
        draw_tasks(frame, app, tasks_area, scroll);
        return;
    }

    if matches!(app.focus, Focus::Panel) {
        let [panel_area] = Layout::horizontal([Constraint::Length(PANEL_WIDTH)]).areas(area);
        draw_panel(frame, app, panel_area);
        return;
    }

    draw_tasks(frame, app, area, scroll);
}

/// Draws the task list, with the detail card below it from `DETAILS_MIN_SCREEN_ROWS` terminal rows.
fn draw_tasks(frame: &mut Frame, app: &App, area: Rect, scroll: &mut ListState) {
    if frame.area().height < DETAILS_MIN_SCREEN_ROWS {
        draw_list(frame, app, area, scroll);
        return;
    }

    let empty = area.height.saturating_sub(lines_height(app) + 2 + 1 + DETAILS_HEIGHT);
    let height = details_height(&app.theme, app.selected_task(), area.width, empty, app.today);
    let [list_area, details_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(height)]).spacing(1).areas(area);
    draw_list(frame, app, list_area, scroll);
    draw_details(frame, &app.theme, app.icons, app.selected_task(), details_area, app.today);
}

/// Draws an error that stops the list from opening, and how to leave.
pub fn draw_error(frame: &mut Frame, theme: &Theme, message: &str) {
    let text = vec![
        Line::from(format!(" {message}")).fg(theme.alert),
        Line::from(" press any key to quit").fg(theme.tertiary),
    ];
    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), frame.area());
}

mod details;
mod help;
mod list;
mod panel;
mod popup;
mod status;
mod style;
mod toast;

#[cfg(test)]
pub use help::HELP;
pub use list::{line, number};

#[cfg(test)]
mod tests;

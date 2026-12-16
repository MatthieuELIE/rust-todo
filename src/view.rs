use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{ListState, Paragraph, Wrap};
use time::Date;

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

/// Draws the filter panel and the task list above the status bar, due dates against `today`; `scroll` keeps the list's offset between frames.
pub fn draw(frame: &mut Frame, app: &App, scroll: &mut ListState, today: Date) {
    let theme = &app.theme;
    let [main_area, status_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());

    let list_alone = frame.area().width < TWO_COLUMNS_MIN_WIDTH;

    if list_alone && matches!(app.focus, Focus::Panel) {
        let [panel_area] = Layout::horizontal([Constraint::Length(PANEL_WIDTH)]).areas(main_area);
        draw_panel(frame, app, panel_area);
    } else {
        let list_area = if list_alone {
            main_area
        } else {
            let [panel_area, list_area] = Layout::horizontal([Constraint::Length(PANEL_WIDTH), Constraint::Fill(1)])
                .spacing(1)
                .areas(main_area);
            draw_panel(frame, app, panel_area);
            list_area
        };

        if frame.area().height >= DETAILS_MIN_SCREEN_ROWS {
            let empty = list_area.height.saturating_sub(lines_height(app) + 2 + 1 + DETAILS_HEIGHT);
            let height = details_height(theme, app.selected_task(), list_area.width, empty, today);
            let [list_area, details_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(height)])
                .spacing(1)
                .areas(list_area);
            draw_list(frame, app, list_area, scroll, today);
            draw_details(frame, theme, app.icons, app.selected_task(), details_area, today);
        } else {
            draw_list(frame, app, list_area, scroll, today);
        }
    }

    draw_status(frame, app, status_area);

    match &app.focus {
        Focus::Help(scroll) => {
            if let Focus::Popup(popup) = &app.under_help {
                draw_popup(frame, app, popup, main_area, today);
            }
            draw_help(frame, app, *scroll, main_area)
        }
        Focus::Popup(popup) => draw_popup(frame, app, popup, main_area, today),
        _ => {}
    }

    for cell in frame.buffer_mut().content.iter_mut() {
        if cell.bg == Color::Reset {
            cell.bg = theme.background;
        }
        if cell.fg == Color::Reset {
            cell.fg = theme.primary;
        }
    }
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

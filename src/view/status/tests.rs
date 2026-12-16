use super::super::tests::{MOCHA, TODAY, app_of, render_in, rows};
use super::*;
use crate::Theme;
use crate::toast::Notice;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::style::Modifier;

const WIDTH: u16 = 109;

fn status_of(app: &App) -> String {
    rows(&render_in(app, WIDTH, 10))[9].clone()
}

fn popup_in(mode: Mode, picker: bool) -> App {
    let mut app = app_of(&["Pay +rent"]);
    app.handle_key(KeyEvent::from(KeyCode::Char('o')), TODAY);

    if let Focus::Popup(popup) = &mut app.focus {
        popup.editor.mode = mode;
        popup.picker = picker.then_some(TODAY);
    }
    app
}

#[test]
fn the_help_hint_shows_at_the_right_edge_in_list_history_panel_normal_and_date_in_mocha() {
    let mut app = app_of(&["Pay +rent"]);
    let buffer = render_in(&app, WIDTH, 10);
    assert!(rows(&buffer)[9].ends_with("? help"));
    assert!(buffer[(WIDTH - 7, 9)].modifier.contains(Modifier::BOLD));
    assert_eq!((buffer[(WIDTH - 7, 9)].fg, buffer[(WIDTH - 5, 9)].fg), (MOCHA.primary, MOCHA.tertiary));
    app.in_history = true;
    assert!(status_of(&app).ends_with("? help"));
    app.in_history = false;
    app.focus = Focus::Panel;
    assert!(status_of(&app).contains(" PANEL") && status_of(&app).ends_with("? help"));
    let normal = status_of(&popup_in(Mode::Normal, false));
    assert!(normal.contains(" NORMAL") && normal.ends_with("? help"), "{normal}");
    let date = status_of(&popup_in(Mode::Normal, true));
    assert!(date.contains(" DATE") && date.ends_with("? help"), "{date}");
}

#[test]
fn nothing_shows_on_the_right_in_insert_and_search_and_the_help_shows_its_block_in_mocha() {
    let insert = status_of(&popup_in(Mode::Insert, false));
    assert!(insert.contains("INSERT") && !insert.contains("help"), "{insert}");

    let mut app = app_of(&["Pay +rent"]);
    app.focus = Focus::Search;
    app.search = "ca".to_string();
    let buffer = render_in(&app, WIDTH, 10);
    assert_eq!(rows(&buffer)[9], " SEARCH  /ca▌");
    assert_eq!(buffer[(1, 9)].bg, MOCHA.accent);

    app.search = String::new();
    app.focus = Focus::Help(0);
    let buffer = render_in(&app, WIDTH, 10);
    let status = rows(&buffer)[9].clone();
    assert!(status.starts_with(" HELP") && !status.contains("? help"), "{status}");
    assert_eq!(buffer[(1, 9)].bg, MOCHA.accent);
}

#[test]
fn a_toast_takes_the_place_of_the_filters_and_the_mode_and_the_help_hint_stay() {
    let mut app = app_of(&["Pay +rent"]);
    app.filter = Some("+rent".to_string());
    app.search = "pay".to_string();
    app.notify(Notice::Reloaded);

    let status = status_of(&app);
    assert!(status.starts_with(" LIST  File reloaded"), "{status}");
    assert!(!status.contains("+rent") && !status.contains("/pay"), "{status}");
    assert!(status.ends_with("? help"), "{status}");
}

#[test]
fn the_search_line_stays_drawn_while_a_toast_is_up() {
    let mut app = app_of(&["Pay +rent"]);
    app.notify(Notice::Copied);
    app.focus = Focus::Search;
    app.search = "ca".to_string();

    assert_eq!(status_of(&app), " SEARCH  /ca▌");
}

#[test]
fn a_toast_too_long_for_the_bar_is_cut_with_an_ellipsis_before_the_keys_on_the_right() {
    let mut app = app_of(&["Pay +rent"]);
    app.notify(Notice::Refused("x".repeat(200)));
    app.handle_key(KeyEvent::from(KeyCode::Char('d')), TODAY);

    let status = status_of(&app);
    assert!(status.starts_with(" LIST  Xxx"), "{status}");
    assert!(status.ends_with("… d ? help"), "{status}");
}

#[test]
fn the_mode_and_filters_stay_on_the_left_with_no_mode_keys_in_mocha() {
    let mut app = app_of(&["Pay +rent"]);
    app.filter = Some("+rent".to_string());
    app.search = "pay".to_string();

    let buffer = render_in(&app, WIDTH, 10);
    let status = rows(&buffer)[9].clone();
    assert!(status.starts_with(" LIST  +rent  /pay "), "{status}");
    assert!(!status.contains("edit") && !status.contains("done"), "{status}");
    assert_eq!((buffer[(1, 9)].bg, buffer[(1, 9)].fg), (MOCHA.accent, MOCHA.on_accent));
    assert!(buffer[(1, 9)].modifier.contains(Modifier::BOLD));
    assert_eq!((buffer[(7, 9)].fg, buffer[(14, 9)].fg), (MOCHA.project, MOCHA.primary));

    app.focus = Focus::Panel;
    assert!(!status_of(&app).contains("filter"));
}

#[test]
fn the_keys_of_a_command_waiting_for_its_end_show_just_left_of_the_help_hint_in_mocha() {
    let key = |app: &mut App, code: KeyCode| app.handle_key(KeyEvent::from(code), TODAY);
    let mut app = app_of(&["Pay +rent"]);

    key(&mut app, KeyCode::Char('d'));
    let buffer = render_in(&app, WIDTH, 10);
    let status = rows(&buffer)[9].clone();
    assert!(status.ends_with(" d ? help"), "{status}");
    assert_eq!(buffer[(WIDTH - 9, 9)].fg, MOCHA.accent);

    key(&mut app, KeyCode::Char('j'));
    assert!(!status_of(&app).contains(" d "));
}

#[test]
fn the_status_bar_says_history_when_the_history_has_the_keys_and_panel_when_the_panel_has_them_in_every_theme() {
    for theme in [MOCHA, Theme::NONE] {
        let mut app = app_of(&["Pay +rent"]);
        app.theme = theme;
        app.in_history = true;
        let buffer = render_in(&app, WIDTH, 10);
        assert!(rows(&buffer)[9].starts_with(" HISTORY "), "{}", rows(&buffer)[9]);
        assert_eq!((buffer[(1, 9)].fg, buffer[(1, 9)].bg), (app.theme.on_accent, app.theme.accent));
        assert!(buffer[(1, 9)].modifier.contains(Modifier::BOLD));

        app.focus = Focus::Panel;
        assert!(status_of(&app).starts_with(" PANEL "), "{}", status_of(&app));

        app.in_history = false;
        app.focus = Focus::List;
        assert!(status_of(&app).starts_with(" LIST "), "{}", status_of(&app));
    }
}

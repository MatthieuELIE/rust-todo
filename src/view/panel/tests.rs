use super::super::tests::{MOCHA, app_of, app_with_every_entry, glyph_cells, panel_rows, render_in, rows};
use super::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::style::Modifier;

#[test]
fn a_filter_gone_from_the_panel_marks_no_entry_in_mocha() {
    let mut app = app_of(&["Pay +rent", "x 2026-09-20 Call +bank"]);
    app.filter = Some("+bank".to_string());
    app.focus = Focus::Panel;

    let buffer = render_in(&app, 70, 10);
    assert_eq!(panel_rows(&buffer)[1], "  All tasks       1");
    assert!(panel_rows(&buffer).iter().all(|row| !row.starts_with('→')));
    assert_eq!(buffer[(6, 1)].bg, MOCHA.background);
}

#[test]
fn the_panel_puts_coloured_projects_and_contexts_under_grey_headers_and_drops_an_empty_section_in_mocha() {
    let buffer = render_in(&app_of(&["Pay +rent", "Call +bank @phone"]), 70, 11);

    assert_eq!(
        panel_rows(&buffer)[1..9],
        [
            "→ All tasks       2",
            "",
            " PROJECTS",
            "  +bank           1",
            "  +rent           1",
            "",
            " CONTEXTS",
            "  @phone          1"
        ]
    );
    assert_eq!((buffer[(2, 3)].fg, buffer[(2, 7)].fg), (MOCHA.secondary, MOCHA.secondary));
    assert!(buffer[(2, 3)].modifier.contains(Modifier::BOLD));
    assert_eq!(
        (buffer[(3, 4)].fg, buffer[(3, 8)].fg, buffer[(3, 1)].fg),
        (MOCHA.project, MOCHA.context, MOCHA.primary)
    );
    assert_eq!(buffer[(19, 4)].fg, MOCHA.tertiary);

    let waiting = panel_rows(&render_in(&app_of(&["Design wait:figma +app"]), 70, 11));
    assert_eq!(waiting[1..5], ["→ All tasks       1", "  Waiting         1", "", " PROJECTS"]);

    let contexts_only = panel_rows(&render_in(&app_of(&["Call @phone"]), 70, 11));
    assert_eq!(contexts_only[3], " CONTEXTS");
    assert!(!contexts_only.iter().any(|row| row.contains("PROJECTS")));
}

#[test]
fn the_due_entry_is_red_with_an_overdue_task_and_yellow_with_tasks_of_the_day_only_in_mocha() {
    let late = render_in(&app_of(&["Pay rent due:2026-09-26", "Call due:2026-09-01"]), 70, 11);
    let today = render_in(&app_of(&["Pay rent due:2026-09-26"]), 70, 11);

    assert_eq!(panel_rows(&late)[1..3], ["→ All tasks       2", "  Due             2"]);
    assert_eq!((late[(3, 2)].fg, today[(3, 2)].fg), (MOCHA.alert, MOCHA.due_today));

    let mut picked = app_of(&["Pay rent due:2026-09-26", "Call due:2026-09-01"]);
    picked.filter = Some(DUE_NOW.to_string());
    let picked = render_in(&picked, 70, 11);
    assert_eq!(panel_rows(&picked)[2], "→ Due             2");
    assert_eq!(picked[(3, 2)].fg, MOCHA.alert);
}

#[test]
fn a_sleeping_overdue_task_leaves_the_due_entry_yellow_in_mocha() {
    let buffer = render_in(&app_of(&["Pay rent due:2026-09-26", "Call due:2026-09-01 t:2026-10-01"]), 70, 11);

    assert_eq!(panel_rows(&buffer)[2], "  Due             1");
    assert_eq!(buffer[(3, 2)].fg, MOCHA.due_today);
}

#[test]
fn an_overdue_task_waking_today_turns_the_due_entry_red_in_mocha() {
    let buffer = render_in(&app_of(&["Call due:2026-09-01 t:2026-09-26"]), 70, 11);

    assert_eq!(panel_rows(&buffer)[2], "  Due             1");
    assert_eq!(buffer[(3, 2)].fg, MOCHA.alert);
}

#[test]
fn the_panel_cuts_a_long_name_at_its_column() {
    let buffer = render_in(&app_of(&["Pay +abcdefghijklmnopqrst"]), 70, 10);

    assert!(panel_rows(&buffer).contains(&"  +abcdefghijkl   1".to_string()));
}

#[test]
fn with_icons_the_section_headers_icons_stand_in_the_column_of_the_entries_icons() {
    let mut app = app_with_every_entry();
    app.icons = true;

    let found = glyph_cells(&render_in(&app, 109, 36));

    let column = |glyph| found.iter().find(|(found, ..)| *found == glyph).unwrap().1;

    for header in ['\u{f07b}', '\u{f1fa}'] {
        assert_eq!(column(header), column('\u{f0ca}'), "{header:?}");
    }
}

#[test]
fn in_the_history_the_panel_icon_is_grey() {
    let mut app = app_with_every_entry();
    app.icons = true;
    app.in_history = true;

    let buffer = render_in(&app, 109, 36);

    let all = glyph_cells(&buffer).into_iter().find(|(glyph, ..)| *glyph == '\u{f0ca}').unwrap();
    assert_eq!(buffer[(all.1, all.2)].fg, MOCHA.secondary);
}

#[test]
fn icons_do_not_change_the_width_of_the_panel_entries() {
    let mut app = app_with_every_entry();
    let plain = panel_rows(&render_in(&app, 109, 36));
    app.icons = true;

    let iconed = panel_rows(&render_in(&app, 109, 36));

    let entries = |rows: &[String]| {
        rows.iter()
            .filter(|row| row.ends_with(char::is_numeric))
            .map(|row| row.chars().count())
            .collect::<Vec<_>>()
    };
    assert_eq!(entries(&plain), entries(&iconed));
    assert!(entries(&plain).len() >= 5);
}

fn lone_panel_rows(lines: &[&str], width: u16) -> Vec<String> {
    let mut app = app_of(lines);
    app.handle_key(KeyEvent::from(KeyCode::Tab));

    rows(&render_in(&app, width, 10))
}

#[test]
fn below_70_columns_the_lone_panel_takes_the_whole_width_with_its_counts_on_the_right_edge() {
    for width in [40, 60, 69] {
        let rows = lone_panel_rows(&["Pay +rent"], width);
        let inner = usize::from(width) - 2;

        assert_eq!(rows[0], format!("┏{}┓", "━".repeat(inner)), "{width}");
        assert_eq!(rows[1], format!("┃{:<1$}  1 ┃", "→ All tasks", inner - 4), "{width}");
    }
}

#[test]
fn the_lone_panel_shows_whole_a_name_longer_than_13_characters_that_fits_in_the_card() {
    let rows = lone_panel_rows(&["Pay +lesateliersdejulia"], 60);

    assert_eq!(rows[4], format!("┃  {:<51}   1 ┃", "+lesateliersdejulia"));
}

#[test]
fn the_lone_panel_shows_whole_a_name_that_exactly_fills_the_card() {
    let name = "+".to_string() + &"a".repeat(30);

    let rows = lone_panel_rows(&[&format!("Pay {name}")], 40);

    assert_eq!(rows[4], format!("┃  {name}   1 ┃"));
}

#[test]
fn the_lone_panel_ends_a_name_too_long_for_the_card_with_an_ellipsis_before_its_count() {
    let rows = lone_panel_rows(&["Pay +abcdefghijklmnopqrstuvwxyzabcdefgh"], 40);

    assert_eq!(rows[4], "┃  +abcdefghijklmnopqrstuvwxyzabc…   1 ┃");
}

#[test]
fn the_lone_panel_counts_columns_to_cut_a_name_of_wide_characters() {
    let name = "+".to_string() + &"漢".repeat(20);

    let rows = lone_panel_rows(&[&format!("Pay {name}")], 40);

    let shown = format!("+{}…", "漢 ".repeat(14));
    assert_eq!(rows[4], format!("┃  {shown}    1 ┃"));
}

#[test]
fn at_70_columns_the_panel_keeps_its_cut_at_13_characters_icon_included() {
    let mut app = app_of(&["Pay +abcdefghijklmnopqrst"]);
    app.icons = true;
    app.handle_key(KeyEvent::from(KeyCode::Tab));

    let buffer = render_in(&app, 70, 10);

    assert_eq!(panel_rows(&buffer)[4], "  +abcdefghijkl   1");
}

#[test]
fn the_lone_panel_measures_a_name_of_lam_alef_pairs_as_it_is_drawn() {
    let long = "+".to_string() + &"لا".repeat(20);
    let short = "+".to_string() + &"لا".repeat(5);

    let cut_rows = lone_panel_rows(&[&format!("Pay {long}")], 40);
    let whole_rows = lone_panel_rows(&[&format!("Pay {short}")], 40);

    assert_eq!(cut_rows[4], format!("┃  +{}ل…   1 ┃", "لا".repeat(14)));
    assert_eq!(whole_rows[4], format!("┃  {short}{}   1 ┃", " ".repeat(20)));
}

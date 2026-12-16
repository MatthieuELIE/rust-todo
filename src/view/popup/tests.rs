use super::super::tests::{MOCHA, TODAY, add_popup, app_of, render, render_in, render_with_cursor, rows};
use crate::editor::{Editor, Mode};
use crate::theme::Theme;
use crate::tui::{App, DUE_NOW, Focus, Popup, SLEEPING, Target, WAITING};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Position;
use ratatui::style::Modifier;
use time::macros::date;

#[test]
fn the_popup_wraps_its_text_under_its_title_with_the_terminal_cursor_on_its_cell_while_the_status_bar_says_insert_in_mocha() {
    let mut app = app_of(&["Pay +rent"]);
    app.filter = Some("+rent".to_string());
    let mut editor = Editor::default();
    editor.text = "Call the bank about the loan and ask for a quote".to_string();
    editor.cursor = 5;
    app.focus = Focus::Popup(Popup {
        editor,
        target: Target::Add,
        selected: 0,
        picker: None,
    });

    let (buffer, cursor) = render_with_cursor(&app, 50, 10);
    let rows = rows(&buffer);
    let top = rows.iter().position(|row| row.contains("┏ ADD (+rent) ━━━")).expect("popup top");

    assert!(rows[top + 1].contains("┃Call the bank about the loan and ask  ┃"), "{}", rows[top + 1]);
    assert!(rows[top + 2].contains("┃for a quote                           ┃"), "{}", rows[top + 2]);
    assert!(rows[top + 3].contains("┗━━━"), "{}", rows[top + 3]);
    let top = top as u16;
    let corner = rows[top as usize].split("┏ ADD").next().expect("row").chars().count() as u16;
    assert_eq!((buffer[(corner, top)].fg, buffer[(corner + 1, top + 1)].bg), (MOCHA.accent, MOCHA.raised));
    assert!(buffer[(corner + 2, top)].modifier.contains(Modifier::BOLD));
    assert_eq!(
        (buffer[(corner + 7, top)].fg, buffer[(corner + 2, top)].fg),
        (MOCHA.project, MOCHA.primary)
    );
    assert_eq!(buffer[(11, top + 1)].symbol(), "t");
    assert_eq!(cursor, Some(Position::new(11, top + 1)));
    assert!(buffer.content.iter().all(|cell| !cell.modifier.contains(Modifier::REVERSED)));
    assert_eq!(render_with_cursor(&app_of(&["Pay +rent"]), 50, 10).1, None);
    assert_eq!(rows[9], " INSERT  +rent");
    assert_eq!(buffer[(1, 9)].bg, MOCHA.accent);

    if let Focus::Popup(popup) = &mut app.focus {
        popup.editor.mode = Mode::Normal;
    }

    let buffer = render_in(&app, 70, 10);
    assert_eq!(
        self::rows(&buffer)[9],
        " NORMAL  +rent                                                 ? help"
    );
    assert_eq!(buffer[(1, 9)].bg, MOCHA.accent);
}

#[test]
fn the_popup_colours_its_text_as_the_list_colours_a_task_in_mocha() {
    let mut app = app_of(&["Pay rent"]);
    add_popup(&mut app, "(A) 2026-09-01 Call +bank @phone due:2026-09-20 wait:x", 0);

    let (buffer, cursor) = render_with_cursor(&app, 80, 10);
    let row = rows(&buffer).iter().position(|row| row.contains("(A) 2026")).expect("popup line");
    let x = rows(&buffer)[row].split("(A)").next().expect("row").chars().count() as u16;
    let at = |offset: u16| &buffer[(x + offset, row as u16)];

    assert_eq!(
        (at(1).fg, at(4).fg, at(20).fg, at(26).fg),
        (MOCHA.priorities[0], MOCHA.tertiary, MOCHA.project, MOCHA.context)
    );
    assert!(at(1).modifier.contains(Modifier::BOLD));
    assert_eq!((at(15).fg, at(33).fg, at(48).fg), (MOCHA.primary, MOCHA.alert, MOCHA.tertiary));
    assert_eq!(cursor, Some(Position::new(x + 54, row as u16)));
}

#[test]
fn the_popup_greys_the_completion_date_of_a_done_line_but_not_its_marker_in_mocha() {
    let mut app = app_of(&["Pay rent"]);
    add_popup(&mut app, "x 2026-09-20 Old", 0);

    let buffer = render_in(&app, 80, 10);
    let row = rows(&buffer).iter().position(|row| row.contains("x 2026")).expect("popup line");
    let x = rows(&buffer)[row].split("x 2026").next().expect("row").chars().count() as u16;

    assert_eq!(
        (buffer[(x, row as u16)].fg, buffer[(x + 2, row as u16)].fg),
        (MOCHA.primary, MOCHA.tertiary)
    );
}

#[test]
fn the_popup_keeps_its_cursor_on_screen_wherever_the_line_wraps() {
    let mut app = app_of(&["Pay rent"]);
    let cursor_at = |app: &mut App, text: &str, cursor: usize| {
        add_popup(app, text, 0);

        if let Focus::Popup(popup) = &mut app.focus {
            popup.editor.cursor = cursor;
        }
        render_with_cursor(app, 40, 12)
    };

    for length in 1..=64 {
        assert!(cursor_at(&mut app, &"a".repeat(length), length).1.is_some(), "{length} letters");
    }

    let words = "abcd ".repeat(13);

    for cursor in 0..=words.len() {
        assert!(cursor_at(&mut app, &words, cursor).1.is_some(), "words at {cursor}");
    }

    let (buffer, cursor) = cursor_at(&mut app, &"a".repeat(29), 29);
    let cursor = cursor.expect("cursor");
    assert_eq!(
        (buffer[(cursor.x - 1, cursor.y)].symbol(), buffer[(cursor.x + 1, cursor.y)].symbol()),
        ("a", "┃")
    );
    assert!(
        buffer
            .content
            .iter()
            .all(|cell| !cell.modifier.intersects(Modifier::REVERSED | Modifier::HIDDEN))
    );

    let wide = format!("{} bbb", "日".repeat(14));
    let (buffer, cursor) = cursor_at(&mut app, &wide, 14);
    let cursor = cursor.expect("cursor");
    assert_eq!(buffer[(cursor.x - 2, cursor.y)].symbol(), "日");

    add_popup(&mut app, "abcdefghijklmnopqrstuvwx due:", 0);

    if let Focus::Popup(popup) = &mut app.focus {
        popup.picker = Some(TODAY);
    }

    assert!(rows(&render_in(&app, 40, 30)).iter().any(|row| row.contains("Mo Tu We")));
}

#[test]
fn the_completions_drop_down_under_the_tag_with_their_counts_and_the_pick_highlighted_in_mocha() {
    let mut app = app_of(&["Pay +bank", "Call +bank", "Read +books"]);
    add_popup(&mut app, "Buy +b", 1);

    let buffer = render_in(&app, 50, 12);
    let rows = rows(&buffer);
    let y = rows.iter().position(|row| row.contains("Buy +b")).expect("popup line");

    assert_eq!(
        (y + 1..y + 5).map(|y| cells(&rows[y], 9, 12)).collect::<Vec<_>>(),
        ["┏━━━━━━━━━━┓", "┃+bank    2┃", "┃+books   1┃", "┗━━━━━━━━━━┛"]
    );
    let y = y as u16;
    assert_eq!((buffer[(10, y + 2)].fg, buffer[(19, y + 2)].fg), (MOCHA.project, MOCHA.tertiary));
    assert_eq!((buffer[(10, y + 2)].bg, buffer[(10, y + 3)].bg), (MOCHA.raised, MOCHA.selected));
    assert_eq!(buffer[(9, y + 1)].fg, MOCHA.accent);
    assert_eq!(rows[11], " INSERT");
}

#[test]
fn the_completion_pick_is_bold_and_the_others_are_not() {
    let mut app = app_of(&["Pay +bank", "Call +bank", "Read +books"]);
    add_popup(&mut app, "Buy +b", 1);

    let buffer = render_in(&app, 50, 12);
    let y = rows(&buffer).iter().position(|row| row.contains("Buy +b")).expect("popup line") as u16;

    assert!(buffer[(10, y + 3)].modifier.contains(Modifier::BOLD));
    assert!(!buffer[(10, y + 2)].modifier.contains(Modifier::BOLD));
}

#[test]
fn wait_completions_are_greyed_like_the_key_values_of_a_line_in_mocha() {
    let mut app = app_of(&["Design wait:figma"]);
    add_popup(&mut app, "Draw wait:", 0);

    let buffer = render_in(&app, 50, 12);
    let rows = rows(&buffer);
    let y = rows.iter().position(|row| row.contains("┃wait:figma")).expect("drop-down row");
    let x = rows[y].split("┃wait:figma").next().expect("row").chars().count() + 1;
    let (x, y) = (x as u16, y as u16);

    assert_eq!(buffer[(x, y)].fg, MOCHA.tertiary);
}

#[test]
fn the_completions_go_above_the_tag_when_there_is_no_room_below() {
    let mut app = app_of(&["Pay +bank", "Call @phone"]);
    add_popup(
        &mut app,
        "Call the bank about the loan and ask for a quote on the new rent then ring back the agent to settle the fee and the deposit and after that ask @ph",
        0,
    );

    let rows = rows(&render_in(&app, 50, 10));
    let y = rows.iter().position(|row| row.contains("ask @ph")).expect("tag line");
    let x = rows[y].split("@ph").next().expect("row").chars().count() - 1;

    assert_eq!(
        (y - 3..y).map(|y| cells(&rows[y], x, 12)).collect::<Vec<_>>(),
        ["┏━━━━━━━━━━┓", "┃@phone   1┃", "┗━━━━━━━━━━┛"]
    );
}

#[test]
fn the_date_picker_drops_down_under_due_colon_as_a_month_from_monday_with_the_pick_in_the_accent_and_today_yellow_in_mocha() {
    let mut app = app_of(&["Pay rent"]);
    add_popup(&mut app, "Ship due:", 0);

    if let Focus::Popup(popup) = &mut app.focus {
        popup.picker = Some(date!(2026 - 09 - 28));
    }

    let buffer = render_in(&app, 60, 20);
    let rows = rows(&buffer);
    let y = rows.iter().position(|row| row.contains("┃Mo Tu")).expect("weekdays row");
    let x = rows[y].split("┃Mo Tu").next().expect("row").chars().count();

    assert_eq!(cells(&rows[y - 2], x + 1, 4), "due:");
    assert_eq!(
        (y - 1..y + 7).map(|y| cells(&rows[y], x, 22)).collect::<Vec<_>>(),
        [
            "┏ SEPTEMBER 2026 ━━━━┓",
            "┃Mo Tu We Th Fr Sa Su┃",
            "┃    1  2  3  4  5  6┃",
            "┃ 7  8  9 10 11 12 13┃",
            "┃14 15 16 17 18 19 20┃",
            "┃21 22 23 24 25 26 27┃",
            "┃28 29 30            ┃",
            "┗━━━━━━━━━━━━━━━━━━━━┛",
        ]
    );
    let (x, y) = (x as u16, y as u16);
    assert_eq!(buffer[(x + 1, y)].fg, MOCHA.tertiary);
    let pick = &buffer[(x + 1, y + 5)];
    assert_eq!((pick.fg, pick.bg), (MOCHA.accent, MOCHA.selected));
    assert!(pick.modifier.contains(Modifier::BOLD));
    assert_eq!((buffer[(x + 4, y + 5)].bg, buffer[(x + 4, y + 5)].fg), (MOCHA.raised, MOCHA.primary));
    assert_eq!(buffer[(x, y - 1)].fg, MOCHA.accent);
    let popup = rows.iter().position(|row| row.contains("╭ ADD ")).expect("popup top");
    let corner = rows[popup].split("╭ ADD").next().expect("row").chars().count() as u16;
    assert_eq!(buffer[(corner, popup as u16)].fg, MOCHA.separator);
    assert_eq!(render_with_cursor(&app, 60, 20).1, None);
    assert_eq!(
        (buffer[(x + 16, y + 4)].fg, buffer[(x + 13, y + 4)].fg),
        (MOCHA.due_today, MOCHA.tertiary)
    );
    assert_eq!(rows[19], " DATE                                                ? help");
    assert_eq!(buffer[(1, 19)].bg, MOCHA.accent);
}

#[test]
fn the_date_picker_drops_down_under_t_colon_from_the_start_of_the_word() {
    let mut app = app_of(&["Pay rent"]);
    add_popup(&mut app, "Ship t:", 0);

    if let Focus::Popup(popup) = &mut app.focus {
        popup.picker = Some(TODAY);
    }

    let rows = rows(&render_in(&app, 60, 20));
    let y = rows.iter().position(|row| row.contains("┃Mo Tu")).expect("weekdays row");
    let x = rows[y].split("┃Mo Tu").next().expect("row").chars().count();
    assert_eq!(cells(&rows[y - 2], x + 1, 3), "t: ");
}

#[test]
fn the_date_picker_stays_above_the_status_bar_on_a_small_screen() {
    let mut app = app_of(&["Pay rent"]);

    add_popup(&mut app, "Ship the parcel to the bank due:", 0);

    if let Focus::Popup(popup) = &mut app.focus {
        popup.picker = Some(TODAY);
    }

    let rows = rows(&render_in(&app, 40, 10));
    assert!(rows.iter().any(|row| row.contains("SEPTEMBER")));
    assert_eq!(rows[9], " DATE                            ? help");
}

#[test]
fn the_completions_show_five_names_at_most_and_start_under_a_tag_with_an_accent() {
    let mut app = app_of(&["a +b1 +b2 +b3 +b4 +b5 +b6 +école"]);

    add_popup(&mut app, "Buy +b", 0);
    let rows = rows(&render_in(&app, 50, 16));
    assert_eq!(rows.iter().filter(|row| row.contains("┃+b")).count(), 5);

    add_popup(&mut app, "Buy +é", 0);
    let rows = self::rows(&render_in(&app, 50, 14));
    let y = rows.iter().position(|row| row.contains("Buy +é")).expect("popup line");
    let column = |row: &str, word: &str| row.split(word).next().expect("row").chars().count();
    assert_eq!(column(&rows[y + 1], "┏"), column(&rows[y], "+é") - 1);
}

#[test]
fn the_popup_of_an_add_under_due_names_the_entry() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent};
    let mut app = app_of(&["Pay rent due:2026-09-26"]);
    app.filter = Some(DUE_NOW.to_string());
    app.handle_key(KeyEvent::from(KeyCode::Char('o')), TODAY);

    let rows = rows(&render(&app));

    assert!(rows.iter().any(|row| row.contains("┏ ADD (Due) ━━━")), "{rows:?}");
}

#[test]
fn the_popup_is_titled_by_the_number_of_the_task_edited_and_leaves_waiting_and_sleeping_out_of_an_add() {
    let mut app = app_of(&["Pay rent wait:bank", "Book train t:2026-10-01"]);
    let titled = |app: &App, title: &str| rows(&render_in(app, 50, 10)).iter().any(|row| row.contains(title));

    app.filter = Some(SLEEPING.to_string());
    add_popup(&mut app, "Call", 0);
    assert!(titled(&app, "┏ ADD ━"));

    app.filter = Some(WAITING.to_string());
    add_popup(&mut app, "Call", 0);
    assert!(titled(&app, "┏ ADD ━"));

    if let Focus::Popup(popup) = &mut app.focus {
        popup.target = Target::Edit(1);
    }

    assert!(titled(&app, "┏ EDIT 1 ━"));
}

fn visual_app(theme: Theme, keys: &str) -> App {
    let mut app = app_of(&["Pay rent"]);
    app.theme = theme;
    let mut editor = Editor::new("Call the bank about it".to_string());

    for c in keys.chars() {
        editor.handle_key(KeyEvent::from(KeyCode::Char(c)));
    }

    app.focus = Focus::Popup(Popup {
        editor,
        target: Target::Add,
        selected: 0,
        picker: None,
    });
    app
}

fn reversed_text(buffer: &Buffer) -> String {
    buffer
        .content
        .iter()
        .filter(|cell| cell.modifier.contains(Modifier::REVERSED))
        .map(|cell| cell.symbol())
        .collect()
}

#[test]
fn the_selection_is_reversed_in_every_theme_and_nothing_else_is_with_the_cursor_on_its_end() {
    for theme in [MOCHA, Theme::TERMINAL, Theme::NONE] {
        let app = visual_app(theme, "fbvee");
        let (buffer, cursor) = render_with_cursor(&app, 50, 10);
        let rows = rows(&buffer);
        let y = rows.iter().position(|row| row.contains("Call")).expect("popup line");
        let x = rows[y].split("Call").next().expect("row").chars().count() as u16;

        assert_eq!(reversed_text(&buffer), "bank about");
        assert_eq!(cursor, Some(Position::new(x + 18, y as u16)));
        assert!(rows[9].contains(" VISUAL ") && rows[9].ends_with("? help"), "{}", rows[9]);
        assert!(
            buffer
                .content
                .iter()
                .all(|cell| !cell.modifier.intersects(Modifier::HIDDEN | Modifier::RAPID_BLINK))
        );
    }
}

#[test]
fn the_selection_and_its_cursor_survive_the_wrapping_of_the_line() {
    let app = visual_app(MOCHA, "fbveee");
    let (buffer, cursor) = render_with_cursor(&app, 40, 10);

    assert_eq!(reversed_text(&buffer).replace(' ', ""), "bankaboutit");
    let cursor = cursor.expect("cursor");
    assert_eq!(buffer[(cursor.x, cursor.y)].symbol(), "t");
}

#[test]
fn a_backwards_selection_puts_the_cursor_on_its_start() {
    let app = visual_app(MOCHA, "fbvb");
    let (buffer, cursor) = render_with_cursor(&app, 50, 10);
    let cursor = cursor.expect("cursor");

    assert_eq!(reversed_text(&buffer), "the b");
    assert_eq!(buffer[(cursor.x, cursor.y)].symbol(), "t");
}

fn cells(row: &str, x: usize, width: usize) -> String {
    row.chars().skip(x).take(width).collect()
}

#[test]
fn the_date_picker_is_thick_and_the_popup_under_it_rounded_in_the_none_theme() {
    let mut app = app_of(&["Pay rent"]);
    app.theme = Theme::NONE;
    add_popup(&mut app, "Ship due:", 0);

    if let Focus::Popup(popup) = &mut app.focus {
        popup.picker = Some(TODAY);
    }

    let rows = rows(&render_in(&app, 60, 20));

    assert!(rows.iter().any(|row| row.contains("┏ SEPTEMBER 2026")), "{rows:#?}");
    assert!(rows.iter().any(|row| row.contains("╭ ADD")), "{rows:#?}");
}

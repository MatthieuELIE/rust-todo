use super::super::tests::{MOCHA, TODAY, app_of, fold_all, list_rows, render, render_in, rows, style_of};
use super::*;

#[test]
fn group_headers_sit_above_their_tasks_with_the_cursor_on_the_same_task_in_mocha() {
    let mut app = app_of(&["c", "(B) b", "(A) a"]);
    app.cursor = 1;

    let buffer = render_in(&app, 76, 11);

    assert_eq!(
        list_rows(&buffer)[1..9],
        [
            format!("   (1)  PRIORITY A  {}", "─".repeat(31)),
            "    3   A  a".to_string(),
            String::new(),
            format!("   (1)  PRIORITY B  {}", "─".repeat(31)),
            "→   2   B  b".to_string(),
            String::new(),
            format!("   (1)  NO PRIORITY  {}", "─".repeat(30)),
            "    1  c".to_string(),
        ]
    );
    assert_eq!(buffer[(34, 5)].bg, MOCHA.selected);
    assert_eq!((buffer[(32, 1)].fg, buffer[(32, 4)].fg), (MOCHA.priorities[0], MOCHA.priorities[1]));
    assert_eq!(
        (buffer[(32, 7)].fg, buffer[(74, 1)].fg, buffer[(27, 1)].fg),
        (MOCHA.secondary, MOCHA.structure, MOCHA.tertiary)
    );
}

#[test]
fn a_folded_group_is_its_header_alone_ended_by_a_marker_and_the_cursor_can_stand_on_it_in_mocha() {
    let mut app = app_of(&["(A) a", "(A) b", "(B) c", "d"]);
    fold_all(&mut app);
    app.cursor = 1;

    let buffer = render_in(&app, 70, 10);

    assert_eq!(
        list_rows(&buffer)[1..7],
        [
            format!("   (2)  PRIORITY A  {} ▸", "─".repeat(23)),
            String::new(),
            format!("→  (1)  PRIORITY B  {} ▸", "─".repeat(23)),
            String::new(),
            format!("   (1)  NO PRIORITY  {} ▸", "─".repeat(22)),
            String::new(),
        ]
    );
    assert_eq!(buffer[(34, 3)].bg, MOCHA.selected);
}

#[test]
fn a_pending_line_keeps_its_text_but_shows_its_priority_as_a_badge_and_colours_date_projects_and_contexts_in_mocha() {
    let text = "2026-09-26 Call  +bank @phone due:2026-10-01 a+b + @";

    assert_eq!(
        line(&MOCHA, 12, &Todo::from_line(&format!("(A) {text}")), TODAY).to_string(),
        format!(" 12   A  {text}")
    );
    let badge = |letter: usize| Style::new().bold().fg(MOCHA.priorities[letter]).bg(MOCHA.badge);
    assert_eq!(style_of(&format!("(A) {text}"), " A "), badge(0));
    assert_eq!(style_of(text, "2026-09-26"), Style::new().fg(MOCHA.tertiary));
    assert_eq!(style_of(text, "+bank"), Style::new().fg(MOCHA.project));
    assert_eq!(style_of(text, "@phone"), Style::new().fg(MOCHA.context));
    assert_eq!(style_of(text, "due:2026-10-01"), Style::new().fg(MOCHA.tertiary));

    for plain in ["Call", "a+b", "+", "@"] {
        assert_eq!(style_of(text, plain), Style::new(), "{plain}");
    }

    for (i, letter) in ['B', 'C', 'D', 'E'].into_iter().enumerate() {
        assert_eq!(style_of(&format!("({letter}) x"), &format!(" {letter} ")), badge(i + 1), "{letter}");
    }
}

#[test]
fn a_done_line_is_greyed_and_struck_through_after_its_number_in_mocha() {
    let line = line(
        &MOCHA,
        3,
        &Todo::from_line("x 2026-09-26 2026-09-20 Call +bank @phone due:2026-09-01"),
        TODAY,
    );

    assert_eq!(line.to_string(), "  3  x 2026-09-26 2026-09-20 Call +bank @phone due:2026-09-01");
    assert!(
        line.iter()
            .skip(1)
            .all(|span| span.style == Style::new().fg(MOCHA.tertiary).crossed_out())
    );
}

#[test]
fn projects_and_contexts_are_coloured_on_screen_in_mocha() {
    let buffer = render(&app_of(&["Call +bank @phone"]));

    assert_eq!(list_rows(&buffer)[1], "→   1  Call +bank @phone");
    assert_eq!(
        (buffer[(36, 1)].fg, buffer[(42, 1)].fg, buffer[(31, 1)].fg),
        (MOCHA.project, MOCHA.context, MOCHA.primary)
    );
}

#[test]
fn an_empty_list_says_nothing_to_do_and_a_search_or_a_filter_that_nothing_matched() {
    let said = |app: &App| list_rows(&render(app))[1].clone();
    let mut app = app_of(&["Pay rent"]);

    assert_eq!(said(&app_of(&[])), "nothing to do, o adds a task");
    app.search = "bank".to_string();
    assert_eq!(said(&app), "no matching task");
    app.search.clear();
    app.filter = Some("+bank".to_string());
    assert_eq!(said(&app), "no matching task");
    app.filter = None;
    app.in_history = true;
    assert_eq!(said(&app), "nothing done");
}

#[test]
fn the_empty_list_message_fits_whole_at_the_floor_width() {
    let buffer = render_in(&app_of(&[]), 40, 10);

    assert!(rows(&buffer)[1].contains("nothing to do, o adds a task"));
}

#[test]
fn the_list_scrolls_one_row_ahead_of_the_cursor() {
    let mut app = App::new((1..=12).map(|n| Todo::from_line(&format!("task{n:02}"))).collect(), TODAY);
    app.cursor = 6;

    let rows = list_rows(&render_in(&app, 70, 10));

    assert!(rows.iter().any(|row| row.contains("task08")), "{rows:?}");
    assert!(!rows.iter().any(|row| row.contains("task09")), "{rows:?}");
}

fn dated_priority_row(width: u16, height: u16) -> String {
    let app = app_of(&["(A) 2026-09-20 a"]);

    rows(&render_in(&app, width, height))[2].clone()
}

#[test]
fn the_creation_date_leaves_a_pending_row_under_a_list_card_of_64_columns() {
    let at_63 = dated_priority_row(86, 10);
    let at_64 = dated_priority_row(87, 10);

    assert!(!at_63.contains("2026-09-20"), "{at_63}");
    assert!(at_63.contains(" A  a"), "{at_63}");
    assert!(at_64.contains(" A  2026-09-20 a"), "{at_64}");
}

#[test]
fn the_badge_leaves_a_pending_row_under_a_list_card_of_53_columns() {
    let at_52 = dated_priority_row(75, 10);
    let at_53 = dated_priority_row(76, 10);

    assert!(!at_52.contains(" A "), "{at_52}");
    assert!(at_52.contains("→   1  a"), "{at_52}");
    assert!(at_53.contains(" A  a"), "{at_53}");
}

#[test]
fn a_list_of_109_by_36_keeps_the_whole_row() {
    assert!(dated_priority_row(109, 36).contains("  1   A  2026-09-20 a"));
}

#[test]
fn a_list_of_80_by_24_drops_the_date_beside_the_panel() {
    let buffer = render_in(&app_of(&["(A) 2026-09-20 a"]), 80, 24);
    let row = &rows(&buffer)[2];

    assert!(row.contains("→   1   A  a"), "{row}");
    assert!(!row.contains("2026-09-20"), "{row}");
}

#[test]
fn a_list_alone_of_50_columns_shows_neither_the_date_nor_the_badge() {
    let row = dated_priority_row(50, 10);

    assert_eq!(row, format!("┃→   1  a{}┃", " ".repeat(40)));
}

fn row_of(line: &str, width: u16) -> String {
    rows(&render_in(&app_of(&[line]), width, 10))[1].clone()
}

#[test]
fn a_pending_row_that_fits_its_card_exactly_gets_no_ellipsis() {
    let text = "a".repeat(41);

    assert_eq!(row_of(&text, 50), format!("┃→   1  {text}┃"));
}

#[test]
fn a_pending_row_one_cell_wider_than_its_card_ends_with_an_ellipsis() {
    let text = "a".repeat(42);

    assert_eq!(row_of(&text, 50), format!("┃→   1  {}…┃", "a".repeat(40)));
}

#[test]
fn a_row_cut_across_a_wide_character_blanks_it_and_ends_with_an_ellipsis() {
    let text = format!("{}漢字", "a".repeat(39));

    assert_eq!(row_of(&text, 50), format!("┃→   1  {} …┃", "a".repeat(39)));
}

#[test]
fn a_cut_row_of_the_card_beside_the_panel_ends_with_an_ellipsis_at_80_by_24() {
    let row = &rows(&render_in(&app_of(&[&format!("(A) {}", "b".repeat(100))]), 80, 24))[2];

    assert!(row.ends_with("b…┃"), "{row}");
}

#[test]
fn a_cut_history_row_ends_with_an_ellipsis_and_one_that_fits_does_not() {
    let history_row = |text: &str| {
        let mut app = app_of(&[]);
        app.in_history = true;
        app.set_history(Ok(format!("x 2026-09-20 {text}\n")));

        rows(&render_in(&app, 50, 10))[1].clone()
    };

    assert_eq!(history_row(&"h".repeat(28)), format!("┃→   1  x 2026-09-20 {}┃", "h".repeat(28)));
    assert_eq!(history_row(&"h".repeat(29)), format!("┃→   1  x 2026-09-20 {}…┃", "h".repeat(27)));
}

#[test]
fn a_scrolled_list_ends_each_visible_cut_row_with_an_ellipsis_and_nothing_else() {
    let long = "w".repeat(60);
    let lines: Vec<String> = (1..=12)
        .map(|i| {
            if i == 8 {
                "seven".to_string()
            } else {
                format!("{long}{i}")
            }
        })
        .collect();
    let mut app = app_of(&lines.iter().map(String::as_str).collect::<Vec<_>>());
    let at_top = rows(&render_in(&app, 50, 10));

    app.cursor = 11;
    let scrolled = rows(&render_in(&app, 50, 10));

    assert_eq!(at_top[1..8].iter().filter(|row| row.ends_with("…┃")).count(), 7);
    assert_eq!(at_top[8], format!("┗{}┛", "━".repeat(48)));
    assert_eq!(
        scrolled[1..8].iter().map(|row| row.ends_with("…┃")).collect::<Vec<_>>(),
        [true, true, false, true, true, true, true]
    );
}

#[test]
fn a_cut_row_just_under_the_list_leaves_the_border_below_it_without_an_ellipsis() {
    let lines: Vec<String> = (1..=12).map(|i| format!("{}{i}", "w".repeat(60))).collect();
    let app = app_of(&lines.iter().map(String::as_str).collect::<Vec<_>>());

    let rows = rows(&render_in(&app, 50, 10));

    assert_eq!(rows[8], format!("┗{}┛", "━".repeat(48)));
}

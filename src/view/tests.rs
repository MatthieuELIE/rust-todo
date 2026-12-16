use super::*;
use crate::editor::Editor;
use crate::todo::Todo;
use crate::tui::{Popup, Target};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Position;
use ratatui::style::{Modifier, Style};
use time::macros::date;

pub(super) const TODAY: Date = date!(2026 - 09 - 26);
pub(super) const MOCHA: Theme = Theme::MOCHA;

pub(super) fn app_of(lines: &[&str]) -> App {
    let mut app = App::new(lines.iter().map(|l| Todo::from_line(l)).collect());
    app.today = Some(TODAY);
    app.theme = MOCHA;
    app
}

pub(super) fn fold_all(app: &mut App) {
    use ratatui::crossterm::event::{KeyCode, KeyEvent};

    for key in ['z', 'M'] {
        app.handle_key(KeyEvent::from(KeyCode::Char(key)), TODAY);
    }
}

pub(super) fn render(app: &App) -> Buffer {
    render_in(app, 70, 10)
}

pub(super) fn render_in(app: &App, width: u16, height: u16) -> Buffer {
    render_with_cursor(app, width, height).0
}

/// The screen and where the terminal's cursor stands, `None` when hidden.
pub(super) fn render_with_cursor(app: &App, width: u16, height: u16) -> (Buffer, Option<Position>) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw(frame, app, &mut ListState::default(), TODAY)).unwrap();
    let backend = terminal.backend();
    (backend.buffer().clone(), backend.cursor_visible().then(|| backend.cursor_position()))
}

pub(super) fn rows(buffer: &Buffer) -> Vec<String> {
    let row = |y| {
        (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>()
            .trim_end()
            .to_string()
    };
    (0..buffer.area.height).map(row).collect()
}

/// Rows of the panel card's inside.
pub(super) fn panel_rows(buffer: &Buffer) -> Vec<String> {
    columns(buffer, 1, PANEL_WIDTH - 1)
}

/// Rows of the right column's cards' inside, the list's and the details'.
pub(super) fn list_rows(buffer: &Buffer) -> Vec<String> {
    columns(buffer, PANEL_WIDTH + 2, buffer.area.width - 1)
}

fn columns(buffer: &Buffer, from: u16, to: u16) -> Vec<String> {
    let row = |y| (from..to).map(|x| buffer[(x, y)].symbol()).collect::<String>().trim_end().to_string();
    (0..buffer.area.height).map(row).collect()
}

#[test]
fn the_list_card_sits_right_of_the_panel_card_with_the_cursor_row_marked_in_the_accent_and_highlighted_in_mocha() {
    let mut app = app_of(&["Pay +rent", "Call +bank @phone", "x 2026-09-20 Old +rent"]);
    app.cursor = 1;

    let buffer = render_in(&app, 70, 10);

    assert_eq!(
        rows(&buffer)[..6],
        [
            "╭────────────────────╮ ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓",
            "│→ All tasks       2 │ ┃    1  Pay +rent                             ┃",
            "│                    │ ┃→   2  Call +bank @phone                     ┃",
            "│ PROJECTS           │ ┃                                             ┃",
            "│  +bank           1 │ ┃                                             ┃",
            "│  +rent           1 │ ┃                                             ┃",
        ]
    );
    assert_eq!(
        (buffer[(23, 0)].fg, buffer[(0, 0)].fg, buffer[(22, 0)].bg),
        (MOCHA.accent, MOCHA.structure, MOCHA.background)
    );
    assert_eq!((buffer[(34, 2)].bg, buffer[(24, 2)].fg), (MOCHA.selected, MOCHA.accent));
    assert_eq!(buffer[(34, 1)].bg, MOCHA.background);
    assert_eq!((buffer[(1, 1)].fg, buffer[(6, 1)].bg), (MOCHA.tertiary, MOCHA.background));
    assert!(buffer[(3, 1)].modifier.contains(Modifier::BOLD));
    assert!(!buffer[(3, 4)].modifier.contains(Modifier::BOLD));
}

#[test]
fn the_accent_and_the_highlight_follow_the_focus_between_the_panel_and_the_list_in_mocha() {
    let mut app = app_of(&["Pay +rent", "Call +bank"]);
    app.filter = Some("+rent".to_string());

    let buffer = render_in(&app, 70, 10);
    assert!(panel_rows(&buffer)[1].starts_with("  All tasks "));
    assert!(panel_rows(&buffer)[5].starts_with("→ +rent "));
    assert_eq!(
        (buffer[(6, 5)].bg, buffer[(1, 5)].fg, buffer[(0, 0)].fg),
        (MOCHA.background, MOCHA.tertiary, MOCHA.structure)
    );

    app.focus = Focus::Panel;
    let buffer = render_in(&app, 70, 10);
    assert_eq!(
        (buffer[(6, 5)].bg, buffer[(1, 5)].fg, buffer[(0, 0)].fg),
        (MOCHA.selected, MOCHA.accent, MOCHA.accent)
    );
    assert_eq!(
        (buffer[(34, 1)].bg, buffer[(24, 1)].fg, buffer[(23, 0)].fg),
        (MOCHA.background, MOCHA.tertiary, MOCHA.structure)
    );

    app.focus = Focus::Search;
    let buffer = render_in(&app, 70, 10);
    assert_eq!(
        (buffer[(34, 1)].bg, buffer[(24, 1)].fg, buffer[(23, 0)].fg),
        (MOCHA.selected, MOCHA.accent, MOCHA.accent)
    );
}

#[test]
fn every_cell_left_unpainted_takes_the_background_and_the_text_colour_and_a_floating_window_its_raised_one_in_mocha() {
    let mut app = app_of(&["Pay +rent"]);
    app.focus = Focus::Help(0);

    let buffer = render_in(&app, 80, 30);

    assert_eq!((buffer[(40, 15)].bg, buffer[(79, 29)].bg), (MOCHA.raised, MOCHA.background));
    assert!(buffer.content.iter().all(|cell| cell.bg != Color::Reset && cell.fg != Color::Reset));
}

pub(super) fn add_popup(app: &mut App, text: &str, selected: usize) {
    let mut editor = Editor::default();
    editor.text = text.to_string();
    editor.cursor = text.chars().count();
    app.focus = Focus::Popup(Popup {
        editor,
        target: Target::Add,
        selected,
        picker: None,
    });
}

#[test]
fn the_terminal_theme_is_the_default_and_paints_no_rgb_cell_on_any_screen() {
    let mut app = app_of(&["(A) Pay +bank @home due:2026-09-20", "(C) Call due:2026-09-26", "x Read +books"]);
    app.theme = Theme::default();
    add_popup(&mut app, "Buy +b", 1);
    let mut screens = vec![render_in(&app, 80, 30)];
    app.focus = Focus::Help(0);
    screens.push(render_in(&app, 80, 30));

    assert_eq!(app.theme.accent, Color::Blue);

    for buffer in screens {
        assert!(
            buffer
                .content
                .iter()
                .all(|cell| !matches!(cell.fg, Color::Rgb(..)) && !matches!(cell.bg, Color::Rgb(..)))
        );
    }
}

#[test]
fn the_terminal_theme_leaves_the_background_and_the_text_to_the_terminal_on_the_cursor_row_too() {
    let mut app = app_of(&["Pay the rent", "Call the bank"]);
    app.theme = Theme::default();

    let buffer = render_in(&app, 80, 30);
    let rows = rows(&buffer);

    for word in ["Pay", "Call"] {
        let y = rows.iter().position(|row| row.contains(word)).expect(word);
        let x = rows[y][..rows[y].find(word).unwrap()].chars().count() as u16;
        let cell = &buffer[(x, y as u16)];
        assert_eq!((cell.fg, cell.bg), (Color::Reset, Color::Reset), "{word}");
    }

    assert_eq!(buffer[(60, 20)].bg, Color::Reset);
}

pub(super) fn style_of(line_text: &str, token: &str) -> Style {
    let line = line(&MOCHA, 1, &Todo::from_line(line_text), TODAY);
    line.iter().find(|span| span.content == token).expect(token).style
}

#[test]
fn the_history_shows_its_lines_and_the_panel_in_light_grey_not_struck_through_and_the_details_keep_their_colours_in_mocha() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent};
    let mut app = app_of(&["Pay +rent"]);
    app.set_history(Ok("x 2026-09-28 2026-09-01 Ship it +work @desk due:2026-09-20\n".to_string()));
    app.handle_key(KeyEvent::from(KeyCode::Char('H')), TODAY);

    let buffer = render_in(&app, 75, 32);

    let line = "→   1  x 2026-09-28 2026-09-01 Ship it +work @des…";
    assert_eq!(list_rows(&buffer)[1], line);
    let cells = (26..74).map(|x| &buffer[(x, 1)]);
    assert!(cells.clone().all(|cell| cell.fg == MOCHA.secondary));
    assert!(cells.clone().all(|cell| !cell.modifier.contains(Modifier::CROSSED_OUT)));
    assert_eq!(
        panel_rows(&buffer)[1..8],
        [
            "→ All tasks       1",
            "",
            " PROJECTS",
            "  +work           1",
            "",
            " CONTEXTS",
            "  @desk           1"
        ]
    );
    assert_eq!(
        (buffer[(3, 1)].fg, buffer[(3, 4)].fg, buffer[(3, 7)].fg),
        (MOCHA.secondary, MOCHA.secondary, MOCHA.secondary)
    );
    assert_eq!(list_rows(&buffer)[25], " Done      2026-09-28");
    assert_eq!(
        (buffer[(35, 26)].fg, buffer[(35, 28)].fg, buffer[(60, 28)].fg),
        (MOCHA.primary, MOCHA.project, MOCHA.context)
    );
    assert!(!rows(&buffer)[31].contains("+done"));
}

#[test]
fn the_none_theme_leaves_every_cell_without_colour() {
    let mut app = app_of(&["(A) Ship +app @work due:2026-09-20 due:2026-09-26", "x Done thing", "Plain"]);
    app.theme = Theme::NONE;

    let buffer = render_in(&app, 75, 20);

    assert!(rows(&buffer).iter().any(|row| row.contains("Ship")));
    assert!(buffer.content.iter().all(|cell| cell.fg == Color::Reset && cell.bg == Color::Reset));
}

#[test]
fn the_error_screen_shows_the_message_and_how_to_leave() {
    let mut terminal = Terminal::new(TestBackend::new(40, 4)).unwrap();

    terminal.draw(|frame| draw_error(frame, &MOCHA, "could not read todo.txt")).unwrap();

    let rows = rows(terminal.backend().buffer());
    assert_eq!(rows[..2], [" could not read todo.txt", " press any key to quit"]);
}

const GLYPHS: [char; 7] = ['\u{f07b}', '\u{f1fa}', '\u{f05a}', '\u{f0ca}', '\u{f073}', '\u{f252}', '\u{f186}'];

/// The private-use glyphs on screen with their position.
pub(super) fn glyph_cells(buffer: &Buffer) -> Vec<(char, u16, u16)> {
    let mut found = Vec::new();

    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            if let Some(glyph) = buffer[(x, y)].symbol().chars().next().filter(|c| ('\u{e000}'..='\u{f8ff}').contains(c)) {
                found.push((glyph, x, y));
            }
        }
    }
    found
}

pub(super) fn app_with_every_entry() -> App {
    app_of(&["(A) Call due:2026-09-01 wait:bank +app @work", "Pay due:2026-09-26", "Book t:2026-10-01"])
}

#[test]
fn without_icons_no_cell_is_in_the_private_use_area() {
    let buffer = render_in(&app_with_every_entry(), 109, 36);

    assert!(glyph_cells(&buffer).is_empty());
}

#[test]
fn with_icons_the_seven_glyphs_stand_before_their_word_in_its_style() {
    let mut app = app_with_every_entry();
    app.icons = true;

    let buffer = render_in(&app, 109, 36);

    let found = glyph_cells(&buffer);
    let words = ["PROJECTS", "CONTEXTS", "DETAILS", "All tasks", "Due", "Waiting", "Sleeping"];
    assert_eq!(found.len(), 7);

    for (glyph, word) in GLYPHS.iter().zip(words) {
        let &(_, x, y) = found.iter().find(|(found, ..)| found == glyph).unwrap();
        let after: String = (x + 1..x + 2 + word.len() as u16).map(|x| buffer[(x, y)].symbol()).collect();
        assert_eq!(after, format!(" {word}"));
        let (icon, first) = (&buffer[(x, y)], &buffer[(x + 2, y)]);
        assert_eq!((icon.fg, icon.modifier), (first.fg, first.modifier), "{word}");
    }

    let due = found.iter().find(|(glyph, ..)| *glyph == '\u{f073}').unwrap();
    assert_eq!(buffer[(due.1, due.2)].fg, MOCHA.alert);
}

fn narrow_app() -> App {
    app_of(&["Pay +rent", "Call +bank @phone"])
}

#[test]
fn below_70_columns_the_list_card_is_alone_on_the_whole_width() {
    let rows = rows(&render_in(&narrow_app(), 69, 10));

    assert_eq!(rows[0], format!("┏{}┓", "━".repeat(67)));
    assert!(rows[1].starts_with("┃→   1  Pay +rent"));
    assert!(rows.iter().all(|row| !row.contains("All tasks")));
}

#[test]
fn at_70_columns_the_panel_and_the_list_stay_side_by_side() {
    let rows = rows(&render_in(&narrow_app(), 70, 10));

    assert_eq!(rows[0], format!("╭{}╮ ┏{}┓", "─".repeat(20), "━".repeat(45)));
    assert!(rows[1].starts_with("│→ All tasks"));
}

#[test]
fn at_60_columns_the_list_card_is_alone_on_the_whole_width() {
    let rows = rows(&render_in(&narrow_app(), 60, 10));

    assert_eq!(rows[0], format!("┏{}┓", "━".repeat(58)));
    assert!(rows.iter().all(|row| !row.contains("All tasks")));
}

#[test]
fn at_60_by_30_the_details_card_sits_under_the_list_card_on_the_whole_width() {
    let app = app_of(&["Pay the rent of the flat before the end of the month +rent @bank due:2026-09-30"]);

    let rows = rows(&render_in(&app, 60, 30));

    let top = rows.iter().position(|row| row.contains("DETAILS")).unwrap();
    assert!(rows[top].starts_with('╭') && rows[top].ends_with('╮'));
    assert_eq!(rows[top].chars().count(), 60);
    assert!(rows[top + 1].starts_with("│ ") && rows[top + 1].ends_with('│'));
    assert!(rows.iter().all(|row| !row.contains("All tasks")));
}

#[test]
fn at_80_by_24_the_panel_and_the_list_stay_side_by_side() {
    let rows = rows(&render_in(&narrow_app(), 80, 24));

    assert_eq!(rows[0], format!("╭{}╮ ┏{}┓", "─".repeat(20), "━".repeat(55)));
}

fn key_in(app: &mut App, code: ratatui::crossterm::event::KeyCode) {
    app.handle_key(ratatui::crossterm::event::KeyEvent::from(code), TODAY);
}

#[test]
fn in_list_alone_tab_shows_the_panel_in_place_of_the_list() {
    use ratatui::crossterm::event::KeyCode;

    let mut app = narrow_app();
    key_in(&mut app, KeyCode::Tab);
    let rows = rows(&render_in(&app, 60, 10));

    assert!(matches!(app.focus, Focus::Panel));
    assert!(rows[1].starts_with("┃→ All tasks"));
    assert!(rows.iter().all(|row| !row.contains("Pay +rent")));
}

#[test]
fn in_list_alone_tab_then_tab_brings_the_list_back() {
    use ratatui::crossterm::event::KeyCode;

    let mut app = narrow_app();
    key_in(&mut app, KeyCode::Tab);
    key_in(&mut app, KeyCode::Tab);
    let rows = rows(&render_in(&app, 60, 10));

    assert!(matches!(app.focus, Focus::List));
    assert!(rows[1].starts_with("┃→   1  Pay +rent"));
    assert!(rows.iter().all(|row| !row.contains("All tasks")));
}

#[test]
fn in_list_alone_enter_in_the_panel_brings_the_list_back() {
    use ratatui::crossterm::event::KeyCode;

    let mut app = narrow_app();
    key_in(&mut app, KeyCode::Tab);
    key_in(&mut app, KeyCode::Enter);
    let rows = rows(&render_in(&app, 60, 10));

    assert!(matches!(app.focus, Focus::List));
    assert!(rows[1].starts_with("┃→   1  Pay +rent"));
    assert!(rows.iter().all(|row| !row.contains("All tasks")));
}

const TOO_SMALL: &str = "terminal too small, 40x10 needed";

fn screen_text(buffer: &Buffer) -> String {
    rows(buffer).join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn at_40_by_10_the_list_is_drawn() {
    let app = app_of(&["Pay +rent", "Call +bank"]);

    let screen = screen_text(&render_in(&app, 40, 10));

    assert!(!screen.contains("too small"));
    assert!(screen.contains("Pay"));
    assert!(screen.contains("LIST"));
}

#[test]
fn under_40_columns_a_message_names_the_floor_size_and_replaces_the_whole_screen() {
    let app = app_of(&["Pay +rent", "Call +bank"]);

    assert_eq!(screen_text(&render_in(&app, 39, 10)), TOO_SMALL);
}

#[test]
fn under_10_rows_a_message_names_the_floor_size_and_replaces_the_whole_screen() {
    let app = app_of(&["Pay +rent", "Call +bank"]);

    assert_eq!(screen_text(&render_in(&app, 40, 9)), TOO_SMALL);
}

#[test]
fn at_20_by_6_the_message_is_there_without_the_status_bar() {
    let app = app_of(&["Pay +rent"]);

    assert_eq!(screen_text(&render_in(&app, 20, 6)), TOO_SMALL);
}

#[test]
fn the_too_small_message_takes_the_theme_colours() {
    let app = app_of(&["Pay +rent"]);

    let buffer = render_in(&app, 20, 6);

    assert_eq!((buffer[(0, 5)].bg, buffer[(0, 0)].fg), (MOCHA.background, MOCHA.primary));
}

#[test]
fn q_and_ctrl_c_quit_while_the_too_small_message_is_shown() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    let quit_by = |key: KeyEvent| {
        let mut app = app_of(&["Pay +rent"]);
        assert!(screen_text(&render_in(&app, 20, 6)).contains("too small"));
        app.handle_key(key, TODAY);
        app.quit
    };

    assert!(quit_by(KeyEvent::from(KeyCode::Char('q'))));
    assert!(quit_by(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)));
}

fn thick_corners(app: &App) -> Vec<(u16, u16)> {
    let buffer = render_in(app, 80, 12);
    let mut thick = Vec::new();

    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            if buffer[(x, y)].symbol() == "┏" {
                thick.push((x, y));
            }
        }
    }

    thick
}

#[test]
fn the_frame_that_gets_the_keys_is_thick_and_the_others_rounded_in_the_none_theme() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent};

    let mut app = app_of(&["Ship it"]);
    app.theme = Theme::NONE;

    assert_eq!(thick_corners(&app), [(PANEL_WIDTH + 1, 0)]);

    app.handle_key(KeyEvent::from(KeyCode::Tab), TODAY);
    assert_eq!(thick_corners(&app), [(0, 0)]);

    app.handle_key(KeyEvent::from(KeyCode::Tab), TODAY);
    app.handle_key(KeyEvent::from(KeyCode::Char('o')), TODAY);
    let popup = thick_corners(&app);
    assert_eq!(popup.len(), 1);
    assert!(![(0, 0), (PANEL_WIDTH + 1, 0)].contains(&popup[0]));

    app.handle_key(KeyEvent::from(KeyCode::Esc), TODAY);
    app.handle_key(KeyEvent::from(KeyCode::Char('?')), TODAY);
    let help = thick_corners(&app);
    assert_eq!(help.len(), 1);
    assert_ne!(help, popup);
}

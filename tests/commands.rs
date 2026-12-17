mod common;

use common::{folder, todo};

#[test]
fn add_do_and_remove_rewrite_the_file_and_a_refused_command_leaves_it_alone() {
    let folder = folder("commands");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "2026-09-01 Call the bank\nPay rent\nx 2026-08-30 Typed by hand\n").unwrap();
    std::fs::write(&done, "x 2026-08-01 Water plants\n").unwrap();

    let said = [
        (todo(&file, &["add", "(B) 2026-09-02 Buy milk"]), ""),
        (todo(&file, &["edit", "2", "(C) Pay rent"]), ""),
        (todo(&file, &["do", "1"]), "done: 2026-09-01 Call the bank\n"),
        (todo(&file, &["rm", "1"]), "removed: (C) Pay rent\n"),
    ];
    let refused = [
        (todo(&file, &["add", "x Buy bread"]), "cannot add a task that is already done\n"),
        (
            todo(&file, &["add", "Buy bread\nx 2026-01-01 Sell it"]),
            "a task is one line, without control characters\n",
        ),
        (todo(&file, &["do", "9"]), "no task numbered 9\n"),
        (todo(&file, &["do", "0"]), "no task numbered 0\n"),
        (todo(&file, &["rm", "0"]), "no task numbered 0\n"),
        (todo(&file, &["do", "1"]), "task 1 is already done\n"),
        (todo(&file, &["rm", "9"]), "no task numbered 9\n"),
    ];

    let (text, history) = (std::fs::read_to_string(&file).unwrap(), std::fs::read_to_string(&done).unwrap());
    std::fs::remove_dir_all(&folder).unwrap();

    for (output, confirmation) in said {
        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), confirmation);
    }

    for (output, error) in refused {
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert_eq!(String::from_utf8_lossy(&output.stderr), error);
    }

    assert_eq!(text, "x 2026-08-30 Typed by hand\n(B) 2026-09-02 Buy milk\n");
    let lines: Vec<&str> = history.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "x 2026-08-01 Water plants");
    let completed = lines[1].strip_prefix("x ").expect("the task moved is done");
    assert_eq!(&completed[10..], " 2026-09-01 Call the bank");
}

#[test]
fn edit_refuses_a_text_holding_a_line_separator_and_leaves_the_file_alone() {
    let folder = folder("edit-separator");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "Pay rent\n").unwrap();

    let output = todo(&file, &["edit", "1", "Pay\u{2028}rent"]);

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "a task is one line, without control characters\n"
    );
    assert_eq!(text, "Pay rent\n");
}

#[test]
fn add_refuses_a_text_holding_a_line_separator() {
    let folder = folder("separator");
    let file = folder.join("todo.txt");

    let output = todo(&file, &["add", "Pay\u{2028}rent"]);

    let exists = file.exists();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "a task is one line, without control characters\n"
    );
    assert!(!exists);
}

#[test]
fn a_file_that_cannot_be_read_is_left_as_it_is() {
    let dir = folder("unreadable");
    let file = dir.join("todo.txt");
    std::fs::write(&file, b"Pay rent\n\xff\n").unwrap();

    let output = todo(&file, &["add", "Buy milk"]);

    let bytes = std::fs::read(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("could not read "));
    assert_eq!(bytes, b"Pay rent\n\xff\n");
}

#[test]
fn add_with_a_refused_config_exits_with_1_naming_the_config_and_creates_no_file() {
    let dir = folder("refused-config");
    let config = dir.join("config/todo/config.toml");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "[theme]\nname = \"mauve\"\n").unwrap();
    let file = dir.join("todo.txt");

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_todo"))
        .env("XDG_CONFIG_HOME", dir.join("config"))
        .env("TODO_FILE", &file)
        .args(["add", "Buy milk"])
        .output()
        .unwrap();

    let code = output.status.code();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let created = file.exists();
    std::fs::remove_dir_all(&dir).unwrap();

    assert_eq!(code, Some(1));
    assert!(stderr.starts_with(&config.display().to_string()));
    assert!(!created);
}

#[test]
fn add_stamps_an_undated_task_with_the_day() {
    let dir = folder("stamp");
    let file = dir.join("todo.txt");
    let _ = std::fs::remove_file(&file);

    assert!(todo(&file, &["add", "Buy bread"]).status.success());

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    let (date, rest) = text.split_at(10);
    assert_eq!(rest, " Buy bread\n");
    let dated = date
        .bytes()
        .enumerate()
        .all(|(i, byte)| if i == 4 || i == 7 { byte == b'-' } else { byte.is_ascii_digit() });
    assert!(dated, "{date}");
}

#[test]
fn add_leaves_a_done_line_that_carries_a_priority_as_it_is() {
    let folder = folder("done-priority");
    let file = folder.join("todo.txt");
    let lines = "x (A) 2026-01-01 imported done\nx 2026-02-02 (C) 2026-01-01 done with prio\n";
    std::fs::write(&file, lines).unwrap();

    assert!(todo(&file, &["add", "new task"]).status.success());

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(text.starts_with(lines), "{text}");
}

#[test]
fn a_file_that_cannot_be_saved_is_left_as_it_is() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("unsaved");
    let file = dir.join("todo.txt");
    let _ = std::fs::remove_file(&file);
    std::fs::write(&file, "Pay rent\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();

    let output = todo(&file, &["add", "Buy milk"]);

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.starts_with("could not save ") && error.ends_with(" (file left unchanged)\n"),
        "{error}"
    );
    assert_eq!(text, "Pay rent\n");
}

#[test]
fn edit_replaces_a_pending_task_and_keeps_its_creation_date() {
    let dir = folder("edit");
    let file = dir.join("todo.txt");
    let before = "(C) 2026-09-01 Call the bank\nx 2026-09-03 2026-09-02 Pay rent\n\nBuy milk\n(B) 2026-09-05 Water plants\n";
    std::fs::write(&file, before).unwrap();

    let unchanged = todo(&file, &["edit", "3", "Buy milk"]);
    let refused = [
        (todo(&file, &["edit", "9", "Buy bread"]), "no task numbered 9\n"),
        (todo(&file, &["edit", "2", "Pay the rent"]), "task 2 is done\n"),
        (todo(&file, &["edit", "1", "x Call the bank"]), "cannot edit a task into a done one\n"),
        (
            todo(&file, &["edit", "1", "(A) "]),
            "a task needs more than +projects, @contexts and key: words\n",
        ),
    ];
    let untouched = std::fs::read_to_string(&file).unwrap();
    assert!(todo(&file, &["edit", "1", "(A) Call the @bank due:2026-10-09"]).status.success());
    assert!(todo(&file, &["edit", "4", "2026-10-01 Water the plants"]).status.success());

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();

    for (output, error) in refused {
        assert!(!output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stderr), error);
    }

    assert!(unchanged.status.success());
    assert!(unchanged.stderr.is_empty());
    assert_eq!(untouched, before);
    assert_eq!(
        text,
        "(A) 2026-09-01 Call the @bank due:2026-10-09\nx 2026-09-03 2026-09-02 Pay rent\nBuy milk\n2026-10-01 Water the plants\n"
    );
}

#[test]
fn edit_by_a_term_replaces_the_one_pending_task_it_matches_and_keeps_its_creation_date() {
    let dir = folder("edit-term");
    let file = dir.join("todo.txt");
    std::fs::write(&file, "2026-09-01 Call the bank ticket:demo/01\n(B) 2026-09-02 Pay rent ticket:demo/02\n").unwrap();

    let output = todo(&file, &["edit", "TICKET:demo/02", "(A) Pay the rent ticket:demo/02"]);

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        text,
        "2026-09-01 Call the bank ticket:demo/01\n(A) 2026-09-02 Pay the rent ticket:demo/02\n"
    );
}

#[test]
fn edit_by_a_term_matching_no_pending_task_or_several_writes_nothing() {
    let dir = folder("edit-term-refused");
    let file = dir.join("todo.txt");
    let before = "Call the bank ticket:demo/01\nPay rent ticket:demo/02\nx 2026-09-03 Water plants ticket:demo/03\n";
    std::fs::write(&file, before).unwrap();

    let refused = [
        (
            todo(&file, &["edit", "ticket:demo/09", "Lorem"]),
            "no pending task matches ticket:demo/09\n",
        ),
        (todo(&file, &["edit", "ticket:demo/0", "Lorem"]), "2 pending tasks match ticket:demo/0\n"),
        (
            todo(&file, &["edit", "ticket:demo/03", "Lorem"]),
            "no pending task matches ticket:demo/03\n",
        ),
    ];

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();

    for (output, error) in refused {
        assert!(!output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stderr), error);
    }

    assert_eq!(text, before);
}

#[test]
fn do_remove_and_edit_act_on_a_sleeping_task() {
    let dir = folder("sleeping-commands");
    let file = dir.join("todo.txt");
    let lines = "Pay rent t:2999-01-01\nCall the bank t:2999-01-01\nBuy milk t:2999-01-01\nWater plants t:2999-01-01\n";
    std::fs::write(&file, lines).unwrap();

    let outputs = [
        todo(&file, &["edit", "4", "Water the plants t:2999-01-01"]),
        todo(&file, &["edit", "milk", "Buy oat milk t:2999-01-01"]),
        todo(&file, &["rm", "2"]),
        todo(&file, &["do", "1"]),
    ];

    let text = std::fs::read_to_string(&file).unwrap();
    for output in outputs {
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }

    assert_eq!(text, "Buy oat milk t:2999-01-01\nWater the plants t:2999-01-01\n");
}

#[test]
fn edit_by_a_term_matching_a_listed_task_and_a_sleeping_one_writes_nothing() {
    let dir = folder("sleeping-edit-ambiguous");
    let file = dir.join("todo.txt");
    let before = "Pay rent +home\nPay the plumber +home t:2999-01-01\n";
    std::fs::write(&file, before).unwrap();

    let output = todo(&file, &["edit", "pay", "Lorem"]);

    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stderr), "2 pending tasks match pay\n");
    assert_eq!(text, before);
}

#[test]
fn edit_refuses_a_term_starting_with_a_dash_and_writes_nothing() {
    let dir = folder("edit-term-dash");
    let file = dir.join("todo.txt");
    let before = "Call the bank ticket:demo/01\nx 2026-09-03 Pay rent ticket:demo/02\n";
    std::fs::write(&file, before).unwrap();

    let refused = [
        (
            todo(&file, &["edit", "-", "Lorem"]),
            "edit takes a term to match, not one to exclude: -\n",
        ),
        (
            todo(&file, &["edit", "--", "-ticket:demo/02", "Lorem"]),
            "edit takes a term to match, not one to exclude: -ticket:demo/02\n",
        ),
    ];

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();

    for (output, error) in refused {
        assert!(!output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stderr), error);
    }

    assert_eq!(text, before);
}

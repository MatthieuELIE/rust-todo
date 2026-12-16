mod common;

use common::{folder, todo};

#[test]
fn reopen_moves_a_task_of_done_txt_to_the_end_of_the_task_file_without_its_completion_date() {
    let folder = folder("reopen");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "Buy milk\n").unwrap();
    let history = "x 2026-09-03 2026-09-02 Pay rent\n\nStray line\nx x Sell it\nx (A) 2026-09-05 Kept as written\nx 2026-09-06 \n";
    std::fs::write(&done, history).unwrap();

    let refused = [
        (todo(&file, &["reopen", "2"]), "task 2 is not done\n"),
        (todo(&file, &["reopen", "3"]), "task 3 cannot be reopened: its text starts with x\n"),
        (
            todo(&file, &["reopen", "5"]),
            "task 5 cannot be reopened: it is only +projects, @contexts and key: words\n",
        ),
        (todo(&file, &["reopen", "9"]), "no task numbered 9\n"),
        (todo(&file, &["reopen", "0"]), "no task numbered 0\n"),
    ];
    let untouched = (std::fs::read_to_string(&file).unwrap(), std::fs::read_to_string(&done).unwrap());
    let reopened = todo(&file, &["reopen", "1"]);

    let (text, left) = (std::fs::read_to_string(&file).unwrap(), std::fs::read_to_string(&done).unwrap());
    std::fs::remove_dir_all(&folder).unwrap();

    for (output, error) in refused {
        assert!(!output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stderr), error);
    }

    assert!(reopened.status.success());
    assert_eq!(String::from_utf8_lossy(&reopened.stdout), "reopened: 2026-09-02 Pay rent\n");
    assert_eq!(untouched, ("Buy milk\n".to_string(), history.to_string()));
    assert_eq!(text, "Buy milk\n2026-09-02 Pay rent\n");
    assert_eq!(left, "\nStray line\nx x Sell it\nx (A) 2026-09-05 Kept as written\nx 2026-09-06 \n");
}

#[test]
fn reopen_drops_the_priority_of_a_line_written_with_one() {
    let folder = folder("reopen-priority");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "").unwrap();
    std::fs::write(folder.join("done.txt"), "x (A) Pay rent\n").unwrap();

    let reopened = todo(&file, &["reopen", "1"]);

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(reopened.status.success());
    assert_eq!(text, "Pay rent\n");
}

#[test]
fn do_writes_the_task_to_done_txt_without_its_wait() {
    let folder = folder("do-wait");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "Mail wait:designer +work\n").unwrap();

    todo(&file, &["do", "1"]);

    let written = std::fs::read_to_string(&done).unwrap();
    assert!(written.trim_end().ends_with("Mail +work") && !written.contains("wait:"), "{written}");
}

#[test]
fn do_writes_a_sleeping_task_to_done_txt_with_its_wake_up_date() {
    let folder = folder("do-sleeping");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "2026-11-01 Pay rent t:2999-01-01 +home\n").unwrap();

    let output = todo(&file, &["do", "1"]);

    let written = std::fs::read_to_string(&done).unwrap();
    assert!(output.status.success());
    assert!(written.trim_end().ends_with(" 2026-11-01 Pay rent t:2999-01-01 +home"), "{written}");
}

#[test]
fn archive_moves_the_done_tasks_to_the_end_of_done_txt_in_file_order() {
    let folder = folder("archive");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "x 2026-09-03 Pay rent\nBuy milk\nx 2026-09-04 Call the bank\n").unwrap();
    std::fs::write(&done, "x 2026-09-01 Water plants").unwrap();

    let output = todo(&file, &["archive"]);

    let (text, archived) = (std::fs::read_to_string(&file).unwrap(), std::fs::read_to_string(&done).unwrap());
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "2 tasks archived\n");
    assert_eq!(text, "Buy milk\n");
    assert_eq!(archived, "x 2026-09-01 Water plants\nx 2026-09-03 Pay rent\nx 2026-09-04 Call the bank\n");
}

#[test]
fn archive_with_no_done_task_says_so_and_writes_no_file() {
    let folder = folder("archive-nothing");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "Buy milk\n\nPay rent\n").unwrap();

    let output = todo(&file, &["archive"]);

    let text = std::fs::read_to_string(&file).unwrap();
    let created = folder.join("done.txt").exists();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(String::from_utf8_lossy(&output.stderr), "nothing to archive\n");
    assert_eq!(text, "Buy milk\n\nPay rent\n");
    assert!(!created);
}

#[test]
fn archive_creates_a_missing_done_txt_readable_by_its_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("archive-absent");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "Buy milk\nx 2026-09-03 Pay rent\n").unwrap();

    let output = todo(&file, &["archive"]);

    let (text, archived) = (std::fs::read_to_string(&file).unwrap(), std::fs::read_to_string(&done).unwrap());
    let mode = std::fs::metadata(&done).unwrap().permissions().mode() & 0o777;
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1 task archived\n");
    assert_eq!(text, "Buy milk\n");
    assert_eq!(archived, "x 2026-09-03 Pay rent\n");
    assert_eq!(mode, 0o600);
}

#[test]
fn archive_reopen_and_do_refuse_a_task_file_that_is_done_txt_itself() {
    let folder = folder("archive-itself");
    let file = folder.join("done.txt");
    std::fs::write(&file, "x 2026-09-03 Pay rent\nBuy milk\n").unwrap();

    let outputs = [todo(&file, &["archive"]), todo(&file, &["reopen", "1"]), todo(&file, &["do", "2"])];

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();

    for output in outputs {
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            format!("the task file is done.txt itself: {}\n", file.display())
        );
    }

    assert_eq!(text, "x 2026-09-03 Pay rent\nBuy milk\n");
}

#[test]
fn archive_adds_no_blank_line_after_a_done_txt_ending_with_a_line_break() {
    let folder = folder("archive-twice");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "x 2026-09-03 Pay rent\n").unwrap();
    std::fs::write(&done, "x 2026-09-01 Water plants\n").unwrap();

    assert!(todo(&file, &["archive"]).status.success());

    let archived = std::fs::read_to_string(&done).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(archived, "x 2026-09-01 Water plants\nx 2026-09-03 Pay rent\n");
}

#[test]
fn archive_leaves_the_task_file_alone_when_done_txt_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("archive-readonly");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "x 2026-09-03 Pay rent\nBuy milk\n").unwrap();
    std::fs::write(&done, "").unwrap();
    std::fs::set_permissions(&done, std::fs::Permissions::from_mode(0o444)).unwrap();

    let output = todo(&file, &["archive"]);

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("could not save "));
    assert_eq!(text, "x 2026-09-03 Pay rent\nBuy milk\n");
}

#[test]
fn archive_does_not_announce_a_count_when_the_task_file_cannot_be_saved() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("archive-unsaved");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "x 2026-09-03 Pay rent\nBuy milk\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();

    let output = todo(&file, &["archive"]);

    std::fs::remove_dir_all(&folder).unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("could not save "));
}

#[test]
fn reopen_leaves_done_txt_alone_when_the_task_file_cannot_be_saved() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("reopen-unsaved");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "Buy milk\n").unwrap();
    std::fs::write(&done, "x 2026-09-03 Pay rent\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();

    let output = todo(&file, &["reopen", "1"]);

    let left = std::fs::read_to_string(&done).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("could not save "));
    assert_eq!(left, "x 2026-09-03 Pay rent\n");
}

#[test]
fn reopen_writes_nothing_when_done_txt_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("reopen-readonly");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "Buy milk\n").unwrap();
    std::fs::write(&done, "x 2026-09-03 Pay rent\n").unwrap();
    std::fs::set_permissions(&done, std::fs::Permissions::from_mode(0o444)).unwrap();

    let output = todo(&file, &["reopen", "1"]);

    let (text, left) = (std::fs::read_to_string(&file).unwrap(), std::fs::read_to_string(&done).unwrap());
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("could not save "));
    assert_eq!(text, "Buy milk\n");
    assert_eq!(left, "x 2026-09-03 Pay rent\n");
}

#[test]
fn do_leaves_the_task_file_alone_when_done_txt_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("do-readonly");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "Pay rent\nBuy milk\n").unwrap();
    std::fs::write(&done, "").unwrap();
    std::fs::set_permissions(&done, std::fs::Permissions::from_mode(0o444)).unwrap();

    let output = todo(&file, &["do", "1"]);

    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("could not save "));
    assert_eq!(text, "Pay rent\nBuy milk\n");
}

#[test]
fn reopen_keeps_the_other_lines_of_done_txt_as_written() {
    let folder = folder("reopen-verbatim");
    let (file, done) = (folder.join("todo.txt"), folder.join("done.txt"));
    std::fs::write(&file, "Buy milk\n").unwrap();
    std::fs::write(&done, "x  2026-09-01   Water   plants\n\nx 2026-09-03 Pay rent\nx 2026-09-04 Call  home").unwrap();

    let output = todo(&file, &["reopen", "2"]);

    let kept = std::fs::read_to_string(&done).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(output.status.success());
    assert_eq!(kept, "x  2026-09-01   Water   plants\n\nx 2026-09-04 Call  home");
}

#[test]
fn do_writes_nothing_when_the_task_file_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("do-unsaved");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "Pay rent\nBuy milk\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();

    let output = todo(&file, &["do", "1"]);

    let created = folder.join("done.txt").exists();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("could not save "));
    assert!(!created);
}

#[test]
fn list_done_since_keeps_the_tasks_completed_on_the_date_or_after_in_file_order() {
    let folder = folder("list-since");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "").unwrap();
    let history =
        "x 2026-11-09 2026-11-01 Pay rent\nx 2026-11-12 Buy milk\nx Water plants\n2026-11-11 Stray line\nx 2026-11-10 2026-11-09 Call the bank\n";
    std::fs::write(folder.join("done.txt"), history).unwrap();

    let output = todo(&file, &["list", "--done", "--since", "2026-11-10"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "  2  x 2026-11-12 Buy milk\n  5  x 2026-11-10 2026-11-09 Call the bank\n"
    );
}

#[test]
fn list_done_since_with_terms_keeps_the_tasks_of_the_period_carrying_every_term() {
    let folder = folder("list-since-terms");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "").unwrap();
    let history = "x 2026-11-09 Plan +projet @review\nx 2026-11-10 Fix +projet @review\nx 2026-11-11 Draft +projet\nx 2026-11-12 Read @review\nx 2026-11-13 Merge @review +projet\n";
    std::fs::write(folder.join("done.txt"), history).unwrap();

    let output = todo(&file, &["list", "--done", "--since", "2026-11-10", "+projet", "@review"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "  2  x 2026-11-10 Fix +projet @review\n  5  x 2026-11-13 Merge @review +projet\n"
    );
}

#[test]
fn list_done_since_a_period_with_nothing_done_says_so_and_succeeds() {
    let folder = folder("list-since-empty");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "").unwrap();
    std::fs::write(folder.join("done.txt"), "x 2026-11-09 Pay rent +home\nx Water plants +home\n").unwrap();

    let outputs = [
        (todo(&file, &["list", "--done", "--since", "2026-11-10"]), "nothing done\n"),
        (todo(&file, &["list", "--done", "--since", "2026-11-10", "+home"]), "no matching task\n"),
    ];

    for (output, message) in outputs {
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        assert_eq!(String::from_utf8_lossy(&output.stderr), message);
    }
}

#[test]
fn list_since_without_done_is_refused_by_the_arguments() {
    let folder = folder("list-since-pending");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "Pay rent\n").unwrap();

    let outputs = [
        (
            todo(&file, &["list", "--since", "2026-11-10"]),
            "required arguments were not provided:\n  --done",
        ),
        (
            todo(&file, &["list", "--due", "--since", "2026-11-10"]),
            "'--due' cannot be used with '--since",
        ),
        (
            todo(&file, &["list", "--sleeping", "--since", "2026-11-10"]),
            "'--sleeping' cannot be used with '--since",
        ),
    ];

    for (output, reason) in outputs {
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn list_done_since_a_value_that_is_not_an_existing_date_is_refused_naming_it() {
    let folder = folder("list-since-not-a-date");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "Pay rent\n").unwrap();
    std::fs::write(folder.join("done.txt"), "x 2026-11-10 Call the bank\n").unwrap();

    for value in ["demain", "2026-99-99", "2026-02-30"] {
        let output = todo(&file, &["list", "--done", "--since", value]);

        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(
            error.contains(&format!("invalid value '{value}' for '--since <SINCE>': not a YYYY-MM-DD date")),
            "{error}"
        );
    }
}

fn locked_folder_with_both_files(name: &str, todo_text: &str) -> (common::Folder, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder(name);
    let file = folder.join("todo.txt");
    std::fs::write(&file, todo_text).unwrap();
    std::fs::write(folder.join("done.txt"), "").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::set_permissions(folder.join("done.txt"), std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::set_permissions(&*folder, std::fs::Permissions::from_mode(0o555)).unwrap();

    (folder, file)
}

#[test]
fn do_says_done_txt_already_holds_the_task_when_the_task_file_cannot_be_saved_after_it() {
    let (folder, file) = locked_folder_with_both_files("do-holds", "Pay rent\nBuy milk\n");

    let output = todo(&file, &["do", "1"]);

    let error = String::from_utf8_lossy(&output.stderr);
    let done = std::fs::read_to_string(folder.join("done.txt")).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        error.starts_with("could not save ") && error.ends_with(" (done.txt already holds the task)\n"),
        "{error}"
    );
    assert!(done.contains("Pay rent"), "{done}");
}

#[test]
fn archive_says_done_txt_already_holds_the_task_when_the_task_file_cannot_be_saved_after_it() {
    let (folder, file) = locked_folder_with_both_files("archive-holds", "x 2026-09-03 Pay rent\nBuy milk\n");

    let output = todo(&file, &["archive"]);

    let error = String::from_utf8_lossy(&output.stderr);
    let done = std::fs::read_to_string(folder.join("done.txt")).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        error.starts_with("could not save ") && error.ends_with(" (done.txt already holds the task)\n"),
        "{error}"
    );
    assert!(done.contains("Pay rent"), "{done}");
}

#[test]
fn do_still_says_file_left_unchanged_when_done_txt_cannot_be_created() {
    use std::os::unix::fs::PermissionsExt;
    let folder = folder("do-nothing-written");
    let file = folder.join("todo.txt");
    std::fs::write(&file, "Pay rent\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::set_permissions(&*folder, std::fs::Permissions::from_mode(0o555)).unwrap();

    let output = todo(&file, &["do", "1"]);

    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        error.starts_with("could not save ") && error.ends_with(" (file left unchanged)\n"),
        "{error}"
    );
}

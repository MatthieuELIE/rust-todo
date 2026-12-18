#![cfg(unix)]

#[allow(dead_code)]
mod common;

use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use common::{Folder, folder};

const DEADLINE: Duration = Duration::from_secs(10);

/// `todo` running in a terminal of 109×36 that `script` opens, its output gathered as it comes.
struct Pty {
    child: Child,
    stdin: ChildStdin,
    output: Arc<Mutex<Vec<u8>>>,
    reader: Option<JoinHandle<()>>,
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn sized_command(args: &[&str]) -> Vec<String> {
    let run = r#"/bin/stty cols 109 rows 36; exec "$0" "$@""#;
    [
        vec![
            "/bin/sh".to_string(),
            "-c".to_string(),
            run.to_string(),
            env!("CARGO_BIN_EXE_todo").to_string(),
        ],
        args.iter().map(|arg| arg.to_string()).collect(),
    ]
    .concat()
}

fn script(command: &[String]) -> Command {
    let mut script = Command::new("/usr/bin/script");

    if cfg!(target_os = "macos") {
        script.args(["-q", "/dev/null"]).args(command);
    } else {
        let quoted: Vec<String> = command.iter().map(|word| format!("'{}'", word.replace('\'', r"'\''"))).collect();
        script.args(["-qec", &quoted.join(" "), "/dev/null"]);
    }
    script
}

fn gather(mut stdout: ChildStdout, output: Arc<Mutex<Vec<u8>>>) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let mut chunk = [0; 4096];
        while let Ok(read) = stdout.read(&mut chunk)
            && read > 0
        {
            output.lock().unwrap().extend_from_slice(&chunk[..read]);
        }
    })
}

fn wait_until(done: impl Fn() -> bool, timeout_message: impl Fn() -> String) {
    let start = Instant::now();

    while !done() {
        assert!(start.elapsed() < DEADLINE, "{}", timeout_message());
        std::thread::sleep(Duration::from_millis(20));
    }
}

impl Pty {
    fn open(dir: &Path, args: &[&str], no_color: bool) -> Pty {
        let mut command = script(&sized_command(args));
        command
            .env_clear()
            .env("PATH", format!("{}:/bin", dir.join("bin").display()))
            .env("SHELL", "/bin/sh")
            .env("TERM", "xterm-256color")
            .env("HOME", dir)
            .env("TODO_FILE", dir.join("todo.txt"))
            .env("XDG_CONFIG_HOME", dir.join("config"));

        if no_color {
            command.env("NO_COLOR", "1");
        }

        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let output = Arc::new(Mutex::new(Vec::new()));
        let reader = gather(child.stdout.take().unwrap(), Arc::clone(&output));

        Pty {
            child,
            stdin,
            output,
            reader: Some(reader),
        }
    }

    fn screen(&self) -> String {
        String::from_utf8_lossy(&self.output.lock().unwrap()).into_owned()
    }

    fn wait_for(&self, text: &str) {
        wait_until(
            || self.screen().contains(text),
            || format!("{text:?} never showed in {:?}", self.screen()),
        );
    }

    fn press(&mut self, keys: &str) {
        self.stdin.write_all(keys.as_bytes()).unwrap();
        self.stdin.flush().unwrap();
    }

    fn finish(mut self) -> (ExitStatus, String) {
        let start = Instant::now();

        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                self.reader.take().unwrap().join().unwrap();
                return (status, self.screen());
            }

            if start.elapsed() > DEADLINE {
                panic!("todo did not exit: {:?}", self.screen());
            }

            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

fn dir_with(name: &str, tasks: &str) -> Folder {
    let dir = folder(name);
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    std::fs::create_dir_all(dir.join("config/todo")).unwrap();
    std::fs::write(dir.join("todo.txt"), tasks).unwrap();
    dir
}

fn colours(output: &str) -> bool {
    ["\x1b[38;", "\x1b[48;", "\x1b[39m", "\x1b[49m"].iter().any(|code| output.contains(code))
}

#[test]
fn the_list_opens_full_screen_on_the_tasks_and_q_leaves_it() {
    let dir = dir_with("pty-list", "(A) call the bank\n");
    let mut pty = Pty::open(&dir, &[], false);

    pty.wait_for("bank");
    pty.press("q");
    let (status, output) = pty.finish();

    assert!(status.success(), "{output:?}");
    assert!(output.contains("\x1b[?1049h") && output.contains("\x1b[?1049l"), "{output:?}");
}

#[test]
fn a_refused_config_is_shown_full_screen_until_a_key_is_pressed() {
    let dir = dir_with("pty-error", "call the bank\n");
    std::fs::write(dir.join("config/todo/config.toml"), "[theme]\nname = \"mauve\"\n").unwrap();
    let mut pty = Pty::open(&dir, &[], false);

    pty.wait_for("press");
    pty.press("x");
    let (status, output) = pty.finish();

    assert!(!status.success(), "{output:?}");
    assert!(output.contains("mauve"), "{output:?}");
}

#[test]
fn yy_hands_the_task_line_to_pbcopy_and_says_it_was_copied() {
    let dir = dir_with("pty-copy", "(A) call the bank\n");
    let pbcopy = dir.join("bin/pbcopy");
    std::fs::write(&pbcopy, format!("#!/bin/sh\nexec cat > '{}'\n", dir.join("clipboard").display())).unwrap();
    std::fs::set_permissions(&pbcopy, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut pty = Pty::open(&dir, &[], false);

    pty.wait_for("bank");
    pty.press("yy");
    pty.wait_for("copied");
    pty.press("q");
    pty.finish();

    assert_eq!(std::fs::read_to_string(dir.join("clipboard")).unwrap(), "(A) call the bank");
}

fn wait_for_file(path: &Path) {
    wait_until(|| path.exists(), || format!("{} never showed", path.display()));
}

#[test]
fn gx_runs_the_program_set_for_the_key_unshelled_and_detached_and_the_list_keeps_answering() {
    let dir = dir_with("pty-open", "call the bank +home +bank @phone ticket:a;b'c$(echo_x)\n");
    std::fs::write(dir.join("config/todo/config.toml"), "[open]\nticket = \"~/bin/open-ticket\"\n").unwrap();
    let program = dir.join("bin/open-ticket");
    let script = format!(
        "#!/bin/sh\ncd '{}'\nprintf '%s\\n%s\\n%s\\n' \"$1\" \"$TODO_PROJECTS\" \"$TODO_CONTEXTS\" > got.tmp\nmv got.tmp got\ni=0\nwhile [ ! -e release ] && [ $i -lt 200 ]; do sleep 0.05; i=$((i + 1)); done\n: > outlived\n",
        dir.display()
    );
    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut pty = Pty::open(&dir, &[], false);

    pty.wait_for("bank");
    pty.press("gx");
    wait_for_file(&dir.join("got"));
    pty.press("x");
    pty.wait_for("Task done, press u to undo");
    pty.press("q");
    pty.finish();
    std::fs::write(dir.join("release"), "").unwrap();
    wait_for_file(&dir.join("outlived"));

    let got = std::fs::read_to_string(dir.join("got")).unwrap();
    assert_eq!(got, "a;b'c$(echo_x)\nhome bank\nphone\n");
}

#[test]
fn todo_list_on_a_terminal_under_no_color_keeps_the_bold_and_has_no_colour() {
    let dir = dir_with("pty-no-color", "(A) call the bank\n");

    let (status, output) = Pty::open(&dir, &["list"], true).finish();

    assert!(status.success(), "{output:?}");
    assert!(output.contains("\x1b[1m A "), "{output:?}");
    assert!(!colours(&output), "{output:?}");
}

#[test]
fn a_theme_named_in_the_config_colours_todo_list_on_a_terminal_despite_no_color() {
    let dir = dir_with("pty-named", "(A) call the bank\n");
    std::fs::write(dir.join("config/todo/config.toml"), "[theme]\nname = \"catppuccin-mocha\"\n").unwrap();

    let (status, output) = Pty::open(&dir, &["list"], true).finish();

    assert!(status.success(), "{output:?}");
    assert!(colours(&output), "{output:?}");
}

#[test]
fn x_on_a_task_writes_todo_and_done_files_and_says_so() {
    let dir = dir_with("pty-done", "call the bank\n");
    let mut pty = Pty::open(&dir, &[], false);

    pty.wait_for("bank");
    pty.press("x");
    pty.wait_for("Task done, press u to undo");
    pty.press("q");
    pty.finish();

    assert_eq!(std::fs::read_to_string(dir.join("todo.txt")).unwrap(), "");
    let done = std::fs::read_to_string(dir.join("done.txt")).unwrap();
    assert!(done.starts_with("x ") && done.contains("call the bank"), "{done:?}");
}

#[test]
fn a_task_written_to_the_file_while_the_list_runs_shows_on_screen() {
    let dir = dir_with("pty-outside", "call the bank\n");
    let mut pty = Pty::open(&dir, &[], false);

    pty.wait_for("bank");
    pty.press("/");
    pty.wait_for("SEARCH");
    std::fs::write(dir.join("todo.txt"), "call the bank\nwater the plants\n").unwrap();
    pty.wait_for("plants");
    pty.press("\r");
    pty.press("q");
    let (status, output) = pty.finish();

    assert!(status.success(), "{output:?}");
}

#[test]
fn a_list_at_rest_receives_no_byte_for_a_second_after_the_first_drawing() {
    let dir = dir_with("pty-rest", "call the bank\n");
    let mut pty = Pty::open(&dir, &[], false);

    pty.wait_for("bank");
    std::thread::sleep(Duration::from_millis(700));
    let drawn = pty.screen().len();
    std::thread::sleep(Duration::from_secs(1));
    let at_rest = pty.screen().len();
    pty.press("q");
    pty.finish();

    assert_eq!(at_rest, drawn, "bytes arrived at rest");
}

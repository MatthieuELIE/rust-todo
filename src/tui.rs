use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use ratatui::crossterm::cursor::SetCursorStyle;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use time::Date;

use crate::editor::{Editor, Mode, Outcome, modified};
use crate::filter::list;
use crate::repository;
use crate::theme::Theme;
use crate::toast::{DURATION, Kind, Notice, Toast};
use crate::todo::{DUE, Todo};

const MAX_UNDO: usize = 100;

/// Where the keys go.
#[derive(Default)]
pub enum Focus {
    /// The task list.
    #[default]
    List,
    /// The filter panel.
    Panel,
    /// The search line, in the status bar.
    Search,
    /// The key help over the list, scrolled down by this many lines.
    Help(u16),
    /// The popup where a task is typed.
    Popup(Popup),
}

/// What a change asks of `done.txt`, which is never rewritten from a copy held here.
#[derive(Clone)]
pub enum Move {
    /// Add this done task at its end.
    Append(Todo),
    /// Take this done task out of it: the task with this number when `r` reopened it, else the last line reading as it.
    Remove(Todo, Option<usize>),
}

/// A group of the list, in display order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    /// Pending tasks with this priority.
    Priority(char),
    /// Pending tasks without a priority.
    Unprioritised,
}

impl Group {
    /// The group `todo` is listed under.
    fn of(todo: &Todo) -> Group {
        match todo.priority {
            Some(letter) => Group::Priority(letter),
            None => Group::Unprioritised,
        }
    }
}

/// A row of the list the cursor can stand on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Row {
    /// The task with this number.
    Task(usize),
    /// A folded group, shown as its header.
    Group(Group),
}

/// What is waiting for the clipboard, with the kind that says what the toast tells.
#[derive(Clone, PartialEq, Debug)]
pub enum Clip {
    /// The line of a task.
    Task(String),
    /// A part of the popup's text.
    Part(String),
}

impl Clip {
    /// The text to put in the clipboard.
    pub fn text(&self) -> &str {
        match self {
            Clip::Task(text) | Clip::Part(text) => text,
        }
    }
}

/// A line of the list as drawn.
pub enum Shown<'a> {
    /// A group's header, with its count and whether it is folded.
    Header(Group, usize, bool),
    /// A task with its number.
    Task(usize, &'a Todo),
}

/// State of the interactive list: the tasks and where the user stands in them.
pub struct App {
    /// Tasks in file order; a task's number is its index plus one.
    pub todos: Vec<Todo>,
    /// The day the due dates are read against, brought by each turn of the loop and kept for the drawing.
    pub today: Date,
    /// Position of the selected row among the tasks on screen.
    pub cursor: usize,
    /// First key of a two-key command (`gg`, `gx`, `dd`, `yy`, `p` and a letter, `zM`, `zR`, `za`) waiting for its second key.
    pending: Option<Prefix>,
    /// Set once the user asked to leave.
    pub quit: bool,
    /// The instant of the current turn of the loop, brought by `tick`; a toast started without it counts from the clock.
    pub now: Option<Instant>,
    /// What the status bar says, taken down by `tick` once its time is up.
    pub toast: Option<Toast>,
    /// What `yy` or the popup's `y` asked to copy, taken by the loop of the list.
    pub copy: Option<Clip>,
    /// The program `config.toml` sets under `[open]` for each key.
    pub programs: HashMap<String, PathBuf>,
    /// What `gx` asked to open, taken by the loop of the list.
    pub open: Option<Opening>,
    /// Where the keys go.
    pub focus: Focus,
    /// Where the keys go back to when the help closes: what the help covers while it is open.
    pub under_help: Focus,
    /// Lines of the help the last drawing left out below its box, which bound its scrolling.
    pub help_max: Cell<u16>,
    /// Search terms, separated by whitespace, as `todo list` takes them.
    pub search: String,
    /// Term picked in the panel, `None` for `All tasks`.
    pub filter: Option<String>,
    /// Groups shown folded, as their header alone.
    folded: Vec<Group>,
    /// Tasks as they were before each change, the latest last, with what the change asked of `done.txt`.
    undo: Vec<(Vec<Todo>, Option<Move>)>,
    /// Tasks as they were before each `u`, the latest last, with what the change undone asked of `done.txt`.
    redo: Vec<(Vec<Todo>, Option<Move>)>,
    /// Moves not yet applied to `done.txt`, the oldest first.
    moves: Vec<Move>,
    /// Tasks of `done.txt` in file order, as last read.
    history: Vec<Todo>,
    /// Whether `done.txt` was read since the list opened, the last `H` or the last reload.
    history_read: bool,
    /// Whether the list shows `done.txt` in place of the task file.
    pub in_history: bool,
    /// Colours the list is drawn in.
    pub theme: Theme,
    /// Whether the panel and the detail zone carry Nerd Font icons.
    pub icons: bool,
}

impl App {
    /// Opens the list on its first row.
    pub fn new(todos: Vec<Todo>, today: Date) -> Self {
        App {
            todos,
            today,
            cursor: 0,
            pending: None,
            quit: false,
            now: None,
            toast: None,
            copy: None,
            programs: HashMap::new(),
            open: None,
            focus: Focus::default(),
            under_help: Focus::default(),
            help_max: Cell::new(0),
            search: String::new(),
            filter: None,
            folded: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            moves: Vec::new(),
            history: Vec::new(),
            history_read: false,
            in_history: false,
            theme: Theme::default(),
            icons: false,
        }
    }

    /// Keys typed so far of a command still waiting for its end, in the popup or the list.
    pub fn pending(&self) -> String {
        match &self.focus {
            Focus::Popup(popup) => popup.editor.pending(),
            _ => self.pending.map(Prefix::key).into_iter().collect(),
        }
    }

    /// The terminal cursor's shape: a bar while typing in the popup, a block otherwise, as in Neovim.
    pub fn cursor_shape(&self) -> SetCursorStyle {
        match &self.focus {
            Focus::Popup(popup) if popup.editor.mode == Mode::Insert => SetCursorStyle::SteadyBar,
            _ => SetCursorStyle::SteadyBlock,
        }
    }

    /// Applies one key, keeping the tasks before a change for `u`; tells whether the file must be rewritten.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        let before = self.todos.clone();
        let history = (self.undo.len(), self.redo.len());
        let queued = self.moves.len();
        let write = self.apply(key);

        if write {
            self.drop_gone_filter();
        }

        self.forget_gone_folds();

        if write && history == (self.undo.len(), self.redo.len()) {
            self.remember(before, queued);
        }
        write
    }

    /// Pushes `before` on the undo stack, with the move queued since `queued`, and empties the redo stack.
    fn remember(&mut self, before: Vec<Todo>, queued: usize) {
        if self.undo.len() == MAX_UNDO {
            self.undo.remove(0);
        }

        self.undo.push((before, self.moves.get(queued).cloned()));
        self.redo.clear();
    }

    /// Types pasted `text` as one line into the popup or the search, and drops it elsewhere so it never acts as keys.
    pub fn paste(&mut self, text: &str) {
        let text = text
            .split(crate::todo::is_control)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ");

        match &mut self.focus {
            Focus::Popup(popup) if popup.picker.is_none() => popup.editor.paste(&text),
            Focus::Search => self.search.push_str(&text),
            _ => {}
        }

        self.forget_gone_folds();
    }

    /// Tells that a modified key is no priority letter when `p` was pending.
    fn refuse_modified(&mut self, pending: Option<Prefix>) {
        if pending != Some(Prefix::P) {
            return;
        }

        self.notify(Notice::NotPriority);
    }

    /// Applies one key press to the state and tells whether the file must be rewritten.
    fn apply(&mut self, key: KeyEvent) -> bool {
        let pending = self.pending.take();

        if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
            self.quit = true;
            return false;
        }

        if matches!(self.focus, Focus::List | Focus::Panel) && modified(&key) && key.code != KeyCode::Char('r') {
            self.refuse_modified(pending);
            return false;
        }

        let write = match self.focus {
            Focus::Help(_) => {
                self.help_key(key, pending);
                false
            }
            Focus::Popup(_) => self.popup_key(key),
            Focus::Search => {
                self.search_key(key);
                false
            }
            Focus::Panel => {
                self.panel_key(key);
                false
            }
            Focus::List => self.list_key(key, pending),
        };

        self.clamp_cursor();
        write
    }

    /// Shows `notice` in the status bar for three seconds, in place of the toast already there.
    pub fn notify(&mut self, notice: Notice) {
        let now = self.now.unwrap_or_else(Instant::now);
        self.toast = Some(Toast {
            notice,
            until: now + DURATION,
        });
    }

    /// Notes `now` as the instant of the turn and takes the toast down when its time is up.
    pub fn tick(&mut self, now: Instant) {
        self.now = Some(now);

        if self.toast.as_ref().is_some_and(|toast| toast.expired(now)) {
            self.toast = None;
        }
    }

    /// Whether the toast shown tells of a refusal.
    fn refusal_shown(&self) -> bool {
        is_refusal(self.toast.as_ref())
    }
}

/// Whether `toast` tells of a refusal.
fn is_refusal(toast: Option<&Toast>) -> bool {
    toast.is_some_and(|toast| toast.notice.kind() == Kind::Refusal)
}

mod changes;
mod completions;
mod files;
mod help;
mod list;
mod open;
mod panel;
mod picker;
mod popup;
mod prefix;
mod rows;
mod search;

pub use open::Opening;
pub use panel::{DUE_NOW, SLEEPING, WAITING};
use panel::{missing_word, shows};
pub use popup::{Popup, Target};
use prefix::Prefix;

#[cfg(test)]
mod tests;

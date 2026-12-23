use super::*;

impl App {
    /// Says how copying the line `yy` or the part `y` of the popup asked for went.
    pub fn copied(&mut self, clip: &Clip, copied: io::Result<()>) {
        match (copied, clip) {
            (Ok(()), Clip::Part(_)) => self.notify(Notice::CopiedText),
            (Ok(()), Clip::Task(_)) => self.notify(Notice::Copied),
            (Err(e), _) => self.notify(Notice::Refused(format!("could not copy: {e}"))),
        }
    }

    /// One turn of the loop: reloads when the file, `read` just now, no longer matches `text`, else applies `event`; tells whether to save.
    pub fn turn(&mut self, read: io::Result<String>, text: &mut String, event: Option<Event>, today: Date) -> bool {
        self.today = today;

        match (read, event) {
            (Ok(current), _) if current != *text => {
                self.reload(repository::parse(&current));
                *text = current;
            }
            (Ok(_), Some(Event::Key(key))) if key.kind == KeyEventKind::Press => return self.handle_key(key),
            (Err(e), Some(Event::Key(key))) if key.kind == KeyEventKind::Press => {
                let popup = self.open_popup();
                let before = (
                    self.todos.clone(),
                    self.undo.clone(),
                    self.redo.clone(),
                    self.moves.clone(),
                    self.history.clone(),
                );

                if self.handle_key(key) {
                    (self.todos, self.undo, self.redo, self.moves, self.history) = before;
                    if let Some(popup) = popup {
                        self.focus = Focus::Popup(popup);
                    }
                    self.notify(Notice::Refused(format!("could not read the file: {e} (file left unchanged)")));
                }
            }
            (_, Some(Event::Paste(pasted))) => self.paste(&pasted),
            _ => {}
        }

        false
    }

    /// A copy of the popup when one is open.
    fn open_popup(&self) -> Option<Popup> {
        match &self.focus {
            Focus::Popup(popup) => Some(popup.clone()),
            _ => None,
        }
    }

    /// The save `turn` asked for, destination first: the tasks completed go to the end of `done.txt`, the list is saved to `path`, then the tasks `u` or `r` brought back leave `done.txt`.
    pub fn save(&mut self, path: &Path, text: &mut String) {
        let done_path = repository::done_path(path);
        let (gone, back) = sort_moves(std::mem::take(&mut self.moves));

        self.history_read &= gone.is_empty() && back.is_empty();

        let reopens = back.iter().any(|(_, number)| number.is_some());
        let written = repository::move_to_done(path, &done_path, &self.todos, &gone, !back.is_empty(), reopens);
        let half_done = half_done_notice(&written);
        let saved = written.is_ok();
        let written = written.map_err(|e| io::Error::other(e.to_string()));
        self.saved(written, text, repository::read(path));

        if let Some(notice) = half_done {
            self.notify(notice);
        }

        if !saved {
            return;
        }

        let removals = remove_returned(&done_path, &back);

        if removals.iter().any(|(_, removed)| removed.is_err()) {
            self.undo.clear();
            self.redo.clear();
        }

        if let Some(notice) = removal_notice(&removals) {
            self.notify(notice);
        }
    }

    /// What follows the save `turn` asked for: `text` takes what was `written`, or the tasks go back to the file, `reread` just now, or to `text` when it cannot be read, and the failure is told.
    pub fn saved(&mut self, written: io::Result<String>, text: &mut String, reread: io::Result<String>) {
        match written {
            Ok(written) => *text = written,
            Err(e) => {
                let current = reread.unwrap_or_else(|_| text.clone());
                self.reload(repository::parse(&current));
                self.notify(Notice::Refused(format!("could not save: {e} (file left unchanged)")));
            }
        }
    }

    /// Reads `done.txt`, next to the task file at `path`, when it was not read since the list opened, the last `H`, the last reload or the last save that moved a task.
    pub fn refresh_history(&mut self, path: &Path) {
        if !std::mem::replace(&mut self.history_read, true) {
            self.set_history(repository::read(&repository::done_path(path)));
        }
    }

    /// Takes the tasks of `done.txt`, `read` just now, as the history; a failed read empties it and is told, unless a refusal is already shown.
    pub fn set_history(&mut self, read: io::Result<String>) {
        self.history = repository::parse(&read.unwrap_or_else(|e| {
            if !self.refusal_shown() {
                self.notify(Notice::Refused(format!("could not read done.txt: {e}")));
            }
            String::new()
        }));
    }

    /// Replaces the tasks with a fresh read, cursor on its row, history dropped; an edit and a command under way are cancelled as their task may shift.
    pub fn reload(&mut self, todos: Vec<Todo>) {
        self.todos = todos;
        self.pending = None;
        self.undo.clear();
        self.redo.clear();
        self.moves.clear();
        self.history_read = false;
        self.forget_gone_folds();
        self.clamp_cursor();
        self.drop_gone_filter();
        self.notify(Notice::Reloaded);

        let focus = focus_beneath_help(&mut self.focus, &mut self.under_help);

        if let Focus::Popup(Popup { target: Target::Edit(_), .. }) = focus {
            *focus = Focus::List;
            self.notify(Notice::ReloadedEditCancelled);
        }
    }
}

#[cfg(test)]
mod tests;

/// The focus the keys go back to: the one the help covers when it is open.
fn focus_beneath_help<'a>(focus: &'a mut Focus, under_help: &'a mut Focus) -> &'a mut Focus {
    if matches!(focus, Focus::Help(_)) {
        return under_help;
    }

    focus
}

type Returned = Vec<(Todo, Option<usize>)>;

type Removals = Vec<(bool, io::Result<bool>)>;

/// Splits the moves into the tasks to append to `done.txt` and the tasks to remove from it, with their number.
fn sort_moves(moves: Vec<Move>) -> (Vec<Todo>, Returned) {
    let (mut gone, mut back) = (Vec::new(), Vec::new());

    for moved in moves {
        match moved {
            Move::Append(todo) => gone.push(todo),
            Move::Remove(todo, number) => back.push((todo, number)),
        }
    }

    (gone, back)
}

/// The notice of a move that failed once `done.txt` already held the task.
fn half_done_notice(written: &Result<String, repository::MoveError>) -> Option<Notice> {
    match written {
        Err(e @ repository::MoveError::Failed { moved: true, .. }) => {
            Some(Notice::Refused(format!("could not save: {e} (done.txt already holds the task)")))
        }
        _ => None,
    }
}

/// Removes each returned task from `done.txt`, telling for each whether it was a reopening and whether a line went.
fn remove_returned(done_path: &Path, back: &Returned) -> Removals {
    back.iter()
        .map(|(todo, number)| (number.is_some(), repository::remove_task(done_path, *number, &todo.to_line())))
        .collect()
}

/// The notice of the first failed removal, else of the last task missing from `done.txt`.
fn removal_notice(removals: &Removals) -> Option<Notice> {
    let failed = removals.iter().find_map(|(reopened, removed)| match removed {
        Err(e) => Some(Notice::Refused(format!("{}, but done.txt still holds the task: {e}", verb(*reopened)))),
        Ok(_) => None,
    });

    if failed.is_some() {
        return failed;
    }

    removals
        .iter()
        .rfind(|(_, removed)| matches!(removed, Ok(false)))
        .map(|(reopened, _)| Notice::GoneFromDone { reopened: *reopened })
}

/// Returns "reopened" for a reopened task, "undone" otherwise.
fn verb(reopened: bool) -> &'static str {
    if reopened {
        return "reopened";
    }

    "undone"
}

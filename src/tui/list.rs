use super::*;

impl App {
    /// Applies a key typed in the list, `pending` being the first key of a two-key command; tells whether to write.
    pub(super) fn list_key(&mut self, key: KeyEvent, pending: Option<Prefix>) -> bool {
        let rows = self.rows();
        let last = rows.len().saturating_sub(1);
        let row = rows.get(self.cursor).copied();

        let selected = match row {
            Some(Row::Task(number)) => Some(number),
            _ => None,
        };

        let writes = match key.code {
            KeyCode::Char('x') => pending != Some(Prefix::G),
            KeyCode::Char('o' | 'p' | 'u') | KeyCode::Enter => true,
            KeyCode::Char('d') => pending == Some(Prefix::D),
            KeyCode::Char('r') => key.modifiers == KeyModifiers::CONTROL,
            _ => false,
        };

        if self.in_history && writes {
            self.notify(Notice::HistoryReadOnly);
            return false;
        }

        match key.code {
            KeyCode::Char(c @ ('a'..='e' | ' ')) if pending == Some(Prefix::P) => return self.prioritize_selected(selected, c),
            _ if pending == Some(Prefix::P) => self.notify(Notice::NotPriority),
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('j') | KeyCode::Down => self.cursor = (self.cursor + 1).min(last),
            KeyCode::Char('k') | KeyCode::Up => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Char('p') => self.pending = Some(Prefix::P),
            KeyCode::Char('M') if pending == Some(Prefix::Z) => self.fold_all(row),
            KeyCode::Char('R') if pending == Some(Prefix::Z) => self.unfold_all(row),
            KeyCode::Char('a') if pending == Some(Prefix::Z) => self.toggle_fold(row),
            KeyCode::Char('z') => self.pending = Some(Prefix::Z),
            KeyCode::Char('u') => return self.step(true),
            KeyCode::Char('r') if key.modifiers == KeyModifiers::CONTROL => return self.step(false),
            KeyCode::Char('r') if self.in_history && key.modifiers.is_empty() => return self.reopen_selected(selected),
            KeyCode::Char('g') if pending == Some(Prefix::G) => self.cursor = 0,
            KeyCode::Char('g') => self.pending = Some(Prefix::G),
            KeyCode::Char('G') => self.cursor = last,
            KeyCode::Char('x') if pending == Some(Prefix::G) => self.open_selected(),
            KeyCode::Char('x') => return self.complete_selected(selected),
            KeyCode::Char('d') if pending == Some(Prefix::D) => return self.delete_selected(selected),
            KeyCode::Char('d') => self.pending = Some(Prefix::D),
            KeyCode::Char('y') if pending == Some(Prefix::Y) => match self.selected_task() {
                Some(todo) => self.copy = Some(Clip::Task(crate::commands::list::clean(&todo.to_line()))),
                None => self.notify(Notice::NoTaskUnderCursor),
            },
            KeyCode::Char('y') => self.pending = Some(Prefix::Y),
            KeyCode::Char('o') => self.focus = Focus::Popup(Popup::new(Editor::default(), Target::Add)),
            KeyCode::Char('/') => {
                self.search.clear();
                self.focus = Focus::Search;
                self.cursor = 0;
            }
            KeyCode::Esc => {
                self.search.clear();
                self.filter = None;
                self.cursor = 0;
            }
            KeyCode::Enter => self.edit_selected(selected),
            KeyCode::Tab => self.focus = Focus::Panel,
            KeyCode::Char('?') => self.open_help(),
            KeyCode::Char('H') => self.toggle_history(),
            KeyCode::Char('D') => self.show_due(),
            _ => {}
        }

        false
    }

    /// Completes the selected task, moving it to the done file; tells whether to write.
    fn complete_selected(&mut self, selected: Option<usize>) -> bool {
        let Some(number) = selected else {
            return false;
        };

        let mut todo = self.todos.remove(number - 1);
        todo.complete(self.today);
        self.moves.push(Move::Append(todo));
        self.notify(Notice::Done);

        true
    }

    /// Deletes the selected task; tells whether to write.
    fn delete_selected(&mut self, selected: Option<usize>) -> bool {
        let Some(number) = selected else {
            return false;
        };

        self.todos.remove(number - 1);
        self.notify(Notice::Deleted);

        true
    }

    /// Sets the selected task's priority to the letter typed after `p`, a space dropping it; tells whether to write.
    fn prioritize_selected(&mut self, selected: Option<usize>, letter: char) -> bool {
        let Some(number) = selected else {
            return false;
        };

        let priority = (letter != ' ').then(|| letter.to_ascii_uppercase());

        self.set_priority(number, priority)
    }

    /// Reopens the selected task of the history; tells whether to write.
    fn reopen_selected(&mut self, selected: Option<usize>) -> bool {
        let Some(number) = selected else {
            return false;
        };

        self.reopen(number)
    }

    /// Opens the popup on the selected task.
    fn edit_selected(&mut self, selected: Option<usize>) {
        let Some(number) = selected else {
            return;
        };

        let target = Target::Edit(number);
        let editor = Editor::new(self.opening_text(&target));
        self.focus = Focus::Popup(Popup::new(editor, target));
    }

    /// Switches between the list and the history, dropping the filters the history does not have.
    fn toggle_history(&mut self) {
        self.in_history = !self.in_history;

        if matches!(self.filter.as_deref(), Some(DUE_NOW | WAITING | SLEEPING)) {
            self.filter = None;
        }

        self.history_read = false;
        self.cursor = 0;
    }

    /// Filters the list on the tasks due, or says why it cannot.
    fn show_due(&mut self) {
        if self.in_history {
            self.notify(Notice::HistoryReadOnly);
            return;
        }

        if !self.has_due_entry() {
            self.notify(Notice::NothingDue);
            return;
        }

        if !self.tasks_due_in_search() {
            self.notify(Notice::NothingDueMatchesSearch);
            return;
        }

        if self.filter.as_deref() != Some(DUE_NOW) {
            self.filter = Some(DUE_NOW.to_string());
            self.cursor = 0;
        }
    }

    /// Sets the priority of task `number` unless it is already that or its line would not read back; tells whether to write.
    fn set_priority(&mut self, number: usize, priority: Option<char>) -> bool {
        let todo = &mut self.todos[number - 1];
        if todo.priority == priority {
            return false;
        }

        if priority.is_none()
            && let Err(reason) = todo.check_priority_drop()
        {
            self.notify(Notice::Refused(reason));
            return false;
        }

        todo.priority = priority;
        let hidden = !self.follow(number);
        self.notify(Notice::PrioritySet { priority, hidden });

        true
    }
}

#[cfg(test)]
mod tests;

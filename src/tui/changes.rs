use super::*;

/// What `add` or `edit` did with the submitted text.
#[derive(PartialEq)]
pub(super) enum Saved {
    Written,
    Refused,
    Unchanged,
}

impl App {
    /// Tells `reason` in a toast and answers that the text was refused.
    fn refuse(&mut self, reason: String) -> Saved {
        self.notify(Notice::Refused(reason));
        Saved::Refused
    }

    /// Adds the task typed as `text`, cursor on it, the panel term appended when missing; a rejected text is told in a toast.
    pub(super) fn add(&mut self, text: &str) -> Saved {
        let mut todo = match Todo::new_from_input(text, self.today) {
            Ok(todo) => todo,
            Err(e) => return self.refuse(e),
        };

        if let Some(word) = missing_word(&todo, self.filter.as_deref(), self.today) {
            todo.description = format!("{} {word}", todo.description);
        }

        if matches!(self.filter.as_deref(), Some(WAITING | SLEEPING)) {
            self.filter = None;
        }

        self.todos.push(todo);
        let hidden = !self.follow(self.todos.len());
        self.notify(Notice::Added { hidden });
        Saved::Written
    }

    /// Replaces task `number` with `text`, or moves it to `done.txt`, done on `today`, when its `x` was typed; a task with no text word is refused, an unchanged line told in a toast.
    pub(super) fn edit(&mut self, number: usize, text: &str) -> Saved {
        let todo = match Todo::from_input(text) {
            Ok(todo) => todo,
            Err(e) => return self.refuse(e),
        };

        if todo.done && !todo.description.is_empty() {
            return self.complete_from_edit(number, todo);
        }

        if todo.to_line() == self.opening_text(&Target::Edit(number)) {
            self.notify(Notice::NoChanges);
            return Saved::Unchanged;
        }

        if let Err(e) = todo.check_text() {
            return self.refuse(e);
        }

        self.todos[number - 1] = todo;
        self.drop_gone_filter();
        let hidden = !self.follow(number);
        self.notify(Notice::Updated { hidden });
        Saved::Written
    }

    /// Moves the edited task `number`, typed done, to `done.txt`, keeping the creation date the `x` took for the completion date.
    fn complete_from_edit(&mut self, number: usize, mut todo: Todo) -> Saved {
        if todo.created.is_none() && todo.completed == self.todos[number - 1].created {
            todo.created = todo.completed.take();
        }

        todo.complete(self.today);
        self.todos.remove(number - 1);
        self.moves.push(Move::Append(todo));
        self.notify(Notice::Done);
        Saved::Written
    }

    /// Brings task `number` of the history back, pending, at the end of the tasks, as `todo reopen` does and refuses.
    pub(super) fn reopen(&mut self, number: usize) -> bool {
        let mut todo = self.history[number - 1].clone();

        if let Err(reason) = todo.reopen() {
            self.notify(Notice::Refused(format!("task {number} {reason}")));
            return false;
        }

        self.todos.push(todo);
        self.moves.push(Move::Remove(self.history.remove(number - 1), Some(number)));
        self.notify(Notice::Reopened);
        true
    }

    /// Undoes (`back`) or redoes the last change, keeping the current tasks for the way back; says so when there is none.
    pub(super) fn step(&mut self, back: bool) -> bool {
        let (from, to, done, none) = history_sides(back, &mut self.undo, &mut self.redo);

        let Some((todos, moved)) = from.pop() else {
            self.notify(none);
            return false;
        };

        to.push((std::mem::replace(&mut self.todos, todos), moved.clone()));
        self.moves.extend(moved.map(|moved| match moved {
            Move::Append(todo) if back => Move::Remove(todo, None),
            Move::Remove(todo, _) if back => Move::Append(todo),
            moved => moved,
        }));
        self.notify(done);
        true
    }
}

/// The stack to pop, the one to push to, what to say once done and what to say with nothing left.
fn history_sides<'a, T>(back: bool, undo: &'a mut T, redo: &'a mut T) -> (&'a mut T, &'a mut T, Notice, Notice) {
    if back {
        return (undo, redo, Notice::ChangeUndone, Notice::NothingToUndo);
    }

    (redo, undo, Notice::ChangeRedone, Notice::NothingToRedo)
}

#[cfg(test)]
mod tests;

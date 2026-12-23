use super::*;

use super::operator::Operator;
use super::words::{motion, object, run_end};
use crate::todo::Todo;

impl Editor {
    /// Applies a key typed in normal mode, a motion moving the cursor, then keeps the cursor on a character if it stays there.
    pub(super) fn normal(&mut self, code: KeyCode) -> Option<String> {
        let chars: Vec<char> = self.text.chars().collect();
        let (pending, scope, finding) = (self.pending.take(), self.scope.take(), self.finding.take());
        let free = scope.is_none() && pending.is_none_or(Operator::takes_motion);

        if let Some(kind) = finding {
            return self.seek_typed(&chars, pending, kind, code);
        }

        if free && let Some(kind) = Search::from_code(code) {
            (self.pending, self.finding) = (pending, Some(kind));
            return None;
        }

        if free && let KeyCode::Char(key @ (';' | ',')) = code {
            return self.seek_again(&chars, pending, key);
        }

        let copy = self.act(&chars, pending, scope, code);

        if self.mode == Mode::Normal {
            self.clamp_cursor();
        }

        copy
    }

    /// Applies `code` as the next key of the operator `pending`, or as a command when none waits for a motion.
    fn act(&mut self, chars: &[char], pending: Option<Operator>, scope: Option<Scope>, code: KeyCode) -> Option<String> {
        let Some(op) = pending.filter(|op| op.takes_motion()) else {
            self.command(chars, pending, code);
            return None;
        };

        if scope.is_none()
            && let Some(scope) = Scope::from_code(code)
        {
            (self.pending, self.scope) = (pending, Some(scope));
            return None;
        }

        let range = operator_range(chars, self.cursor, code, op, scope)?;

        self.operate(chars, op, range)
    }

    /// Applies a key that is no part of an operator's motion: a priority after `p`, an operator, an insertion, a deletion or a motion.
    fn command(&mut self, chars: &[char], pending: Option<Operator>, code: KeyCode) {
        let (len, at) = (chars.len(), self.cursor);

        if pending == Some(Operator::Priority)
            && let KeyCode::Char(c @ ('a'..='e' | ' ')) = code
        {
            self.set_priority(c);
            return;
        }

        if let KeyCode::Char(key) = code
            && let Some(op) = Operator::from_key(key)
        {
            self.pending = Some(op);
            return;
        }

        match code {
            KeyCode::Char('v') => {
                self.anchor = at;
                self.mode = Mode::Visual;
            }
            KeyCode::Char('x') => self.remove(at, (at + 1).min(len)),
            KeyCode::Char('D') => self.remove(at, len),
            KeyCode::Char('C') => {
                self.remove(at, len);
                self.mode = Mode::Insert;
            }
            KeyCode::Char('i') => self.mode = Mode::Insert,
            KeyCode::Char('a') => {
                self.cursor = (at + 1).min(len);
                self.mode = Mode::Insert;
            }
            KeyCode::Char('I') => {
                self.cursor = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(len);
                self.mode = Mode::Insert;
            }
            KeyCode::Char('A') => {
                self.cursor = len;
                self.mode = Mode::Insert;
            }
            code => self.cursor = motion(chars, at, code).unwrap_or(at),
        }
    }

    /// Applies `d`, `c` or `y` (`op`) to `range`, and returns what `y` copies.
    pub(super) fn operate(&mut self, chars: &[char], op: Operator, range: std::ops::Range<usize>) -> Option<String> {
        match op {
            Operator::Yank => Some(self.yank(chars, range)),
            Operator::Change => {
                self.remove(range.start, range.end);
                self.mode = Mode::Insert;
                None
            }
            Operator::Delete | Operator::Priority => {
                self.remove(range.start, range.end);
                self.clamp_cursor();
                None
            }
        }
    }

    /// Puts the cursor at the start of `range` and returns its characters to copy, the text unchanged.
    pub(super) fn yank(&mut self, chars: &[char], range: std::ops::Range<usize>) -> String {
        self.cursor = range.start;

        chars[range.start..range.end.min(chars.len())].iter().collect()
    }

    /// Keeps the cursor on a character, on the last one when it was past the end.
    pub(super) fn clamp_cursor(&mut self) {
        self.cursor = self.cursor.min(self.text.chars().count().saturating_sub(1));
    }

    /// After `p`, the refusal of a space that would drop a priority the line would then read back otherwise, the command ended.
    pub(super) fn refused_priority_drop(&mut self, code: KeyCode) -> Option<Outcome> {
        if self.pending != Some(Operator::Priority) || code != KeyCode::Char(' ') {
            return None;
        }

        let Err(reason) = Todo::from_line(&self.text).check_priority_drop() else {
            return None;
        };

        self.pending = None;

        Some(Outcome::Notice(Notice::Refused(reason)))
    }

    /// Writes priority `c`, `a` to `e` or a space to drop it, at the start of a pending line, the cursor kept on its character.
    fn set_priority(&mut self, c: char) {
        let todo = Todo::from_line(&self.text);
        if todo.done {
            return;
        }

        let old = priority_width(todo.priority);
        let new = priority_prefix(c);

        self.text.replace_range(..old, &new);
        self.cursor = cursor_after_prefix(self.cursor, old, new.len());
    }
}

/// Characters `(A) ` takes at the start of a line, none without a priority.
fn priority_width(priority: Option<char>) -> usize {
    if priority.is_some() {
        return 4;
    }

    0
}

/// The `(A) ` that writes priority `c`, empty for a space.
fn priority_prefix(c: char) -> String {
    if c == ' ' {
        return String::new();
    }

    format!("({}) ", c.to_ascii_uppercase())
}

/// Where the cursor lands, on the same character, once a prefix of `old` characters became one of `new`.
fn cursor_after_prefix(cursor: usize, old: usize, new: usize) -> usize {
    if cursor < old {
        return cursor.min(new);
    }

    cursor - old + new
}

/// What the key `code` covers after `op`, from the cursor at `at`, or the object of `scope` once `i` or `a` was typed; `None` when it covers nothing.
fn operator_range(chars: &[char], at: usize, code: KeyCode, op: Operator, scope: Option<Scope>) -> Option<std::ops::Range<usize>> {
    let len = chars.len();

    if let Some(scope) = scope {
        let KeyCode::Char(w @ ('w' | 'W')) = code else {
            return None;
        };

        return Some(object(chars, at, w == 'W', scope == Scope::Around));
    }

    if code == KeyCode::Char(op.key()) {
        return Some(0..len);
    }

    if let KeyCode::Char(w @ ('w' | 'W')) = code
        && op == Operator::Change
        && chars.get(at).is_some_and(|c| !c.is_whitespace())
    {
        return Some(at..run_end(chars, at, w == 'W') + 1);
    }

    if let KeyCode::Char('e' | 'E') = code {
        return motion(chars, at, code).map(|end| at..(end + 1).min(len));
    }

    motion(chars, at, code).map(|to| at.min(to)..at.max(to))
}

#[cfg(test)]
mod tests;

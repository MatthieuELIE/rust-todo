use super::changes::Saved;
use super::picker::shift;
use super::*;

/// What the popup's text becomes once submitted.
#[derive(Clone)]
pub enum Target {
    /// A new task.
    Add,
    /// A new line for the task with this number.
    Edit(usize),
}

/// The centred field where a task is typed.
#[derive(Clone)]
pub struct Popup {
    /// The text being typed.
    pub editor: Editor,
    /// What the text is for.
    pub target: Target,
    /// Row picked among the completions of the tag being typed.
    pub selected: usize,
    /// Date picked in the date picker, open while set.
    pub picker: Option<Date>,
}

impl Popup {
    /// A popup opened on `editor`, the first completion and no picker.
    pub fn new(editor: Editor, target: Target) -> Self {
        Self {
            editor,
            target,
            selected: 0,
            picker: None,
        }
    }
}

impl App {
    /// Applies a key typed in the popup, to the date picker when open, arrows and `Tab` to the completions when shown; tells whether to write.
    pub(super) fn popup_key(&mut self, key: KeyEvent) -> bool {
        let (names, selected) = self.completions();
        let Focus::Popup(popup) = &mut self.focus else {
            unreachable!("the popup is open");
        };
        let opens_help = key.code == KeyCode::Char('?')
            && !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            && (popup.picker.is_some() || (popup.editor.mode != Mode::Insert && popup.editor.pending().is_empty()));

        if opens_help {
            self.open_help();
            return false;
        }

        if let Some(date) = popup.picker {
            popup.picker = match key.code {
                _ if key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => Some(date),
                KeyCode::Enter => {
                    popup.editor.complete_date(date);
                    None
                }
                KeyCode::Esc => None,
                code => Some(shift(date, code)),
            };
            return false;
        }

        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match (key.code, ctrl) {
            _ if names.is_empty() => {}
            (KeyCode::Down, _) | (KeyCode::Char('n'), true) => {
                popup.selected = (selected + 1).min(names.len() - 1);
                return false;
            }
            (KeyCode::Up, _) | (KeyCode::Char('p'), true) => {
                popup.selected = selected.saturating_sub(1);
                return false;
            }
            (KeyCode::Tab, _) => {
                popup.editor.complete(&names[selected].0);
                popup.selected = 0;
                return false;
            }
            _ => {}
        }

        popup.selected = 0;
        let outcome = popup.editor.handle_key(key);

        if popup.editor.date_key().is_some() {
            popup.picker = Some(self.today);
        }

        match outcome {
            Outcome::Continue => false,
            Outcome::Notice(notice) => {
                self.notify(notice);
                false
            }
            Outcome::Copy(text) if text.is_empty() => {
                self.notify(Notice::NothingToCopy);
                false
            }
            Outcome::Copy(text) => {
                self.copy = Some(Clip::Part(text));
                false
            }
            outcome => self.close_popup(outcome),
        }
    }

    /// The text the popup held when it opened.
    pub(super) fn opening_text(&self, target: &Target) -> String {
        match target {
            Target::Add => String::new(),
            Target::Edit(number) => self.todos[number - 1].to_line().replace(crate::todo::is_control, " "),
        }
    }

    /// Closes the popup, adding or editing the task when its text was submitted, and tells whether the file must be rewritten; a refused line keeps the popup open.
    fn close_popup(&mut self, outcome: Outcome) -> bool {
        let Focus::Popup(popup) = std::mem::replace(&mut self.focus, Focus::List) else {
            unreachable!("the popup is open");
        };
        let earlier = self.toast.take();

        let saved = match (outcome, &popup.target) {
            (Outcome::Submit, Target::Add) => self.add(&popup.editor.text),
            (Outcome::Submit, Target::Edit(number)) => self.edit(*number, &popup.editor.text),
            (Outcome::Cancel, target) if popup.editor.text != self.opening_text(target) => {
                self.notify(Notice::Discarded);
                Saved::Unchanged
            }
            _ => Saved::Unchanged,
        };

        if saved == Saved::Refused {
            self.focus = Focus::Popup(popup);
        }

        let earlier_refusal = earlier.as_ref().is_some_and(|toast| toast.notice.kind() == Kind::Refusal);

        if self.toast.is_none() && !earlier_refusal {
            self.toast = earlier;
        }
        saved == Saved::Written
    }
}

#[cfg(test)]
mod tests;

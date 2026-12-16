use super::*;

/// What `gx` asked to open: a program to start on a value, with the task's projects and contexts.
#[derive(Clone, PartialEq, Debug)]
pub struct Opening {
    /// The program set for the key.
    pub program: PathBuf,
    /// The value of the key:value, the program's only argument.
    pub value: String,
    /// The task's projects, without their `+`, separated by spaces.
    pub projects: String,
    /// The task's contexts, without their `@`, separated by spaces.
    pub contexts: String,
}

impl App {
    /// Leaves to open the program set for a key:value of the task under the cursor, or says there is no task there or no program for it.
    pub(super) fn open_selected(&mut self) {
        match self.selected_task().map(|todo| opening(todo, &self.programs)) {
            Some(Some(opening)) if opening.value.starts_with('-') => {
                self.notify(Notice::Refused("cannot open a value that starts with -".to_string()));
            }
            Some(Some(opening)) if opening.value.contains(crate::todo::is_control) => {
                self.notify(Notice::Refused("cannot open a value with invisible characters".to_string()));
            }
            Some(Some(opening)) => self.open = Some(opening),
            Some(None) => self.notify(Notice::NothingToOpen),
            None => self.notify(Notice::NoTaskUnderCursor),
        }
    }

    /// Says why the program `gx` asked for could not be opened, and nothing when it was.
    pub fn opened(&mut self, opening: &Opening, opened: io::Result<()>) {
        if let Err(e) = opened {
            self.notify(Notice::Refused(format!("could not open {}: {e}", opening.program.display())));
        }
    }
}

/// The program `programs` sets for the first key:value of `todo` whose key has one, with its value and the task's projects and contexts.
fn opening(todo: &Todo, programs: &HashMap<String, PathBuf>) -> Option<Opening> {
    todo.description
        .split_whitespace()
        .filter(|word| Todo::is_key_value(word))
        .filter_map(|word| word.split_once(':'))
        .find_map(|(key, value)| {
            programs.get(key).map(|program| Opening {
                program: program.clone(),
                value: value.to_string(),
                projects: todo.projects().join(" "),
                contexts: todo.contexts().join(" "),
            })
        })
}

#[cfg(test)]
mod tests;

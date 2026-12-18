use super::words::motion;
use super::*;

impl Editor {
    /// Applies a key typed in visual mode: motions move the cursor, `y` copies the selection, `Esc` or `v` leave; any other key does nothing.
    pub(super) fn visual(&mut self, key: KeyEvent) -> Option<String> {
        let chars: Vec<char> = self.text.chars().collect();
        let finding = self.finding.take();
        if modified(&key) {
            return None;
        }

        let copy = self.visual_key(&chars, finding, key.code);
        self.cursor = self.cursor.min(chars.len().saturating_sub(1));

        copy
    }

    /// Applies the unmodified key `code`, after `f`, `F`, `t` or `T` (`finding`) or not.
    fn visual_key(&mut self, chars: &[char], finding: Option<Search>, code: KeyCode) -> Option<String> {
        if finding.is_none()
            && let Some(kind) = Search::from_code(code)
        {
            self.finding = Some(kind);
            return None;
        }

        let mut copy = None;

        match (finding, code) {
            (_, KeyCode::Esc) | (None, KeyCode::Char('v')) => self.mode = Mode::Normal,
            (Some(kind), code) => {
                self.seek_typed(chars, None, kind, code);
            }
            (None, KeyCode::Char('y')) => {
                copy = self.selection().map(|range| self.yank(chars, range));
                self.mode = Mode::Normal;
            }
            (None, KeyCode::Char(r @ (';' | ','))) => {
                self.seek_again(chars, None, r);
            }
            (None, code) => self.cursor = motion(chars, self.cursor, code).unwrap_or(self.cursor),
        }

        copy
    }

    /// The characters selected in visual mode, both ends included, `None` in any other mode.
    pub fn selection(&self) -> Option<std::ops::Range<usize>> {
        (self.mode == Mode::Visual).then(|| self.anchor.min(self.cursor)..self.anchor.max(self.cursor) + 1)
    }
}

#[cfg(test)]
mod tests;

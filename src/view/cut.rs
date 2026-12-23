use ratatui::style::Style;
use ratatui::text::Span;

/// `text` as it is when it fits in `room` columns, else its start and `…`, cut between graphemes.
pub(super) fn cut(text: &str, room: usize) -> String {
    if drawn_width(text) <= room {
        return text.to_string();
    }

    let kept: String = graphemes(text)
        .into_iter()
        .scan(0, |used, grapheme| {
            *used += symbol_width(&grapheme);
            Some((*used, grapheme))
        })
        .take_while(|(used, _)| *used < room)
        .map(|(_, grapheme)| grapheme)
        .collect();

    format!("{kept}…")
}

/// Columns ratatui draws `text` over, grapheme by grapheme.
pub(super) fn drawn_width(text: &str) -> usize {
    graphemes(text).iter().map(|grapheme| symbol_width(grapheme)).sum()
}

/// The graphemes of `text` as ratatui draws them.
pub(super) fn graphemes(text: &str) -> Vec<String> {
    Span::raw(text)
        .styled_graphemes(Style::new())
        .map(|grapheme| grapheme.symbol.to_string())
        .collect()
}

/// Columns of one grapheme.
fn symbol_width(grapheme: &str) -> usize {
    Span::raw(grapheme).width()
}

#[cfg(test)]
mod tests;

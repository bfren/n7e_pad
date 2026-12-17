//! The column-width table, one source file for the host (`logic.rs`) and the
//! Vim engine (`plugins/vim/src/engine.rs`, which includes it with `#[path]`).

/// Columns a character takes: 2 for East Asian wide and fullwidth characters
/// and emoji, which the edit control draws about two cells wide and Vim and
/// VS Code count as 2 (Markus Kuhn's `wcwidth` ranges, with the newer emoji
/// blocks), else 1.
// shortcut: combining marks count 1, and wide characters outside these ranges 1; add ranges if a file lines up wrong.
pub fn columns(c: u32) -> usize {
    match c {
        0x1100..=0x115F | 0x2329 | 0x232A | 0x2E80..=0x303E | 0x3040..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
        | 0xFE10..=0xFE19 | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F
        | 0x1F680..=0x1F6FF | 0x1F900..=0x1F9FF | 0x1FA70..=0x1FAFF | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

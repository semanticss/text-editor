use crossterm::{
    cursor::{self, MoveTo, SetCursorStyle},
    event::{MouseButton, MouseEvent, MouseEventKind},
    execute, queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};

pub struct Cursor {
    pub abs_pos: usize,
    pub buf_pos: usize,
    pub rel_pos: usize,
    pub row: usize,
    pub col: usize,
}

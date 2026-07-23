use crossterm::{
    cursor::{self, MoveTo, SetCursorStyle},
    event::{MouseButton, MouseEvent, MouseEventKind},
    execute, queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};

use crate::piecetable::{PieceTable, PieceTableError};

pub struct Cursor {
    pub abs_pos: usize, // absolute position within text, should eventually supersede piecetable_pos in main.rs
    pub buf_pos: usize,
    pub rel_pos: usize,
    pub row: usize,
    pub col: usize,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            abs_pos: 0,
            buf_pos: 0,
            rel_pos: 0,
            row: 0,
            col: 0,
        }
    }
}
//-> Result<(usize, usize), Box<dyn std::error::Error>>
impl Cursor {
    pub fn get_cursor_pos_on_left_arrow(
        // hopefully updates cursor information on left error
        &mut self,
        piecetable: &PieceTable,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let x = if piecetable.pieces[self.buf_pos].psuedo_line_position == 0 && self.rel_pos == 0 {
            true
        } else {
            false
        }; // if the cursor is at the very start of a line
        self.abs_pos -= 1;
        (self.buf_pos, self.rel_pos) = piecetable.get_piece_buffer_index(self.abs_pos)?;
        if x {
            self.row -= 1;
            self.col = piecetable.get_absolute_offset_from_line_start(self.buf_pos, self.rel_pos);
        } else {
            self.col -= 1;
        }

        Ok(())
    }

    pub fn get_cursor_pos_on_right_arrow(
        &mut self,
        piecetable: &PieceTable,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let curr_piece = &piecetable.pieces[self.buf_pos];
        let at_end_of_doc =
            if self.buf_pos == piecetable.pieces.len() && self.rel_pos == curr_piece.length {
                true
            } else {
                false
            };

        if at_end_of_doc {
            return Ok(());
        }

        let at_end_of_line = if curr_piece.has_n && self.rel_pos == curr_piece.length {
            true
        } else {
            false
        };

        if at_end_of_line {
            // todo: consider case when next line is shorter than the current line
            self.row += 1;
            self.col = 0;
        }

        Ok(())
    }

    pub fn get_cursor_pos_on_down_arrow(
        // todo: do not allow this to go below last row
        &mut self,
        piecetable: &PieceTable,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let line_offset =
            piecetable.get_absolute_offset_from_line_start(self.buf_pos, self.rel_pos);
        let remaining_pieces = piecetable.get_remaining_pieces(self.buf_pos);
        let remaining_length = piecetable.pieces_to_length(remaining_pieces);
        let abs_shift = line_offset + remaining_length;
        (self.buf_pos, self.rel_pos) =
            piecetable.get_piece_buffer_index(self.abs_pos + abs_shift)?;

        Ok(())
    }
}

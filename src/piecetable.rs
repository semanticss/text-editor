use crate::cursor_logic::Cursor;
use core::fmt;
use std::io;
pub struct Piece {
    pub start: usize,
    pub length: usize,
    pub source: usize, // 0 -> original, 1 -> add
    pub psuedo_line_position: usize,
    pub has_n: bool,
}

impl Default for Piece {
    fn default() -> Self {
        Self {
            start: 0,
            length: 1,
            source: 0,
            psuedo_line_position: 0,
            has_n: false,
        }
    }
}

pub struct PieceTable {
    pub text: String,
    pub original: String,
    pub add: String,
    pub pieces: Vec<Piece>,
}

// when inserting into the document, in order to split the pieces around the thing, i need to know the piece
// that holds the absolute place in my document. i also then need to know the offset within that piece where
// the actual insertion is occuring.

#[derive(Debug, PartialEq, Eq)]
pub enum PieceTableError {
    IndexOutOfBounds { index: usize },
}

impl fmt::Display for PieceTableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PieceTableError::IndexOutOfBounds { index } => {
                write!(f, "yo index {} is hella out bounds gang", index)
            }
        }
    }
}

impl std::error::Error for PieceTableError {}

impl From<PieceTableError> for std::io::Error {
    fn from(error: PieceTableError) -> Self {
        std::io::Error::new(io::ErrorKind::Other, error)
    }
}

impl Default for PieceTable {
    fn default() -> Self {
        Self {
            text: "".to_string(),
            original: " ".to_string(),
            add: " ".to_string(),
            pieces: vec![Piece::default()],
        }
    }
}

impl PieceTable {
    // first number is the index of the piece in the piece table, second number is the index RELATIVE to the length of the piece table.
    // e.g. if the piece table spans 15-25 and is at index 2 in the piece table, and i pass 17 to this function, i will get back
    // (2, 2).
    pub fn get_piece_buffer_index(&self, index: usize) -> Result<(usize, usize), PieceTableError> {
        let mut x = 0usize;

        for (i, piece) in self.pieces.iter().enumerate() {
            if index <= x + piece.length {
                return Ok((i, index - x));
            }
            x += piece.length;
        }

        return Err(PieceTableError::IndexOutOfBounds { index: index });
    }

    // pub fn remove_piece(&mut self, index: usize) -> Result<(), PieceTableError> {
    //     let (buffer_idx, relative_idx) = self.get_piece_buffer_index(index)?;

    //     let affected_piece = &self.pieces[buffer_idx]; // not sure if this means i have consumed the piece or not
    //     let affected_source = affected_piece.source;
    //     let total_len = affected_piece.length;

    //     let left_piece = Piece {
    //         // there is probably a way to do this in place
    //         start: affected_piece.start,
    //         length: relative_idx - 1,
    //         source: affected_source,
    //     };

    //     let right_piece = Piece {
    //         start: affected_piece.start + relative_idx - 1,
    //         length: total_len - relative_idx,
    //         source: affected_source,
    //     };

    //     self.pieces.remove(buffer_idx);
    //     self.pieces.insert(buffer_idx, left_piece);
    //     self.pieces.insert(buffer_idx + 1, right_piece);

    //     Ok(())
    // }
    pub fn get_absolute_offset_from_line_start(
        &mut self,
        buffer_idx: usize,
        relative_idx: usize,
    ) -> usize {
        let mut absolute_line_offset = relative_idx;
        let mut temp = buffer_idx;
        let mut x: bool = false;
        temp -= 1;

        while !x {
            if self.pieces[temp].psuedo_line_position == 0 {
                absolute_line_offset += self.pieces[temp].length;
                x = true;
            } else {
                absolute_line_offset += self.pieces[temp].length;
                temp -= 1;
            }
        }

        absolute_line_offset
    }
    // this (hopefully) gets the line after the line the cursor is on.
    pub fn get_next_line(&mut self, buffer_idx: usize) -> (usize, usize) {
        let mut temp = buffer_idx;
        let start: usize;
        let mut x: bool = false;

        while !x {
            if self.pieces[temp].psuedo_line_position == 0 {
                x = true;
            } else {
                temp += 1;
            }
        }

        start = temp;
        x = false;

        while !x {
            if self.pieces[temp].has_n {
                x = true;
            } else {
                temp += 1;
            }
        }

        (start, temp)
    }

    pub fn pieces_to_length(&mut self, indices: (usize, usize)) -> usize {
        let mut temp = 0;
        for i in indices.0..indices.1 {
            temp += &self.pieces[i].length;
        }
        temp
    }

    // this (hopefully) returns the range of indices that is the index of the current piecetable to the index of the piece that is the last in the line
    pub fn get_remaining_pieces(&mut self, buffer_idx: usize) -> (usize, usize) {
        let mut x: bool = false;
        let mut temp = buffer_idx;

        while !x {
            if self.pieces[temp].has_n {
                x = true;
            } else {
                temp += 1;
            }
        }

        (buffer_idx + 1, temp)
    }

    pub fn calculate_cursor_pos(
        &mut self,
        index: usize,
        cursor: Cursor,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let line_offset = self.get_absolute_offset_from_line_start(cursor.buf_pos, cursor.rel_pos);
        let remaining_pieces = self.get_remaining_pieces(cursor.buf_pos);
        let remaining_length = self.pieces_to_length(remaining_pieces);
        let abs_shift = line_offset + remaining_length;
        let (new_buf_pos, new_rel_pos) = self.get_piece_buffer_index(cursor.abs_pos + abs_shift)?;
        Ok(())
    }

    // do that shi
    pub fn insert_piece(&mut self, index: usize, s: &str) -> Result<(), PieceTableError> {
        let mut has_newline = false;
        let insert_start = self.add.len();
        self.add += &s.to_string();
        let (buffer_idx, relative_idx) = self.get_piece_buffer_index(index)?;

        let affected_piece = &self.pieces[buffer_idx]; // not sure if this means i have consumed the piece or not
        let affected_source = affected_piece.source;
        let total_len = affected_piece.length;

        if s.contains("\n") {
            has_newline = true;
        }

        if has_newline {
            let left_piece = Piece {
                start: affected_piece.start,
                length: relative_idx,
                source: affected_source,
                psuedo_line_position: affected_piece.psuedo_line_position - 1,
                has_n: false,
            };

            let new_piece = Piece {
                start: insert_start,
                length: s.len(),
                source: 1, // always added
                psuedo_line_position: affected_piece.psuedo_line_position,
                has_n: true,
            };

            let right_piece = Piece {
                start: affected_piece.start + relative_idx,
                length: total_len - relative_idx,
                source: affected_source,
                psuedo_line_position: 0,
                has_n: false,
            };

            let affected_piece_indices = self.get_remaining_pieces(buffer_idx);
            let next_line_indices = self.get_next_line(buffer_idx);

            for i in next_line_indices.0..next_line_indices.1 {
                self.pieces[i].psuedo_line_position += 1;
            }

            for i in affected_piece_indices.0..affected_piece_indices.1 {
                self.pieces[i].psuedo_line_position = i - affected_piece_indices.0;
            }

            self.pieces.remove(buffer_idx);
            self.pieces.insert(buffer_idx - 1, left_piece);
            self.pieces.insert(buffer_idx, new_piece);
            self.pieces.insert(buffer_idx + 1, right_piece);
        } else {
            let left_piece = Piece {
                // there is probably a way to do this in place
                start: affected_piece.start,
                length: relative_idx,
                source: affected_source,
                psuedo_line_position: affected_piece.psuedo_line_position - 1,
                has_n: false,
            };

            let new_piece = Piece {
                start: insert_start,
                length: s.len(),
                source: 1, // always added
                psuedo_line_position: affected_piece.psuedo_line_position,
                has_n: false,
            };

            let right_piece = Piece {
                start: affected_piece.start + relative_idx,
                length: total_len - relative_idx,
                source: affected_source,
                psuedo_line_position: affected_piece.psuedo_line_position + 1,
                has_n: false,
            };

            let affected_piece_indices = self.get_remaining_pieces(buffer_idx);
            for i in affected_piece_indices.0..affected_piece_indices.1 {
                self.pieces[i].psuedo_line_position += 1;
            }

            self.pieces.remove(buffer_idx);
            self.pieces.insert(buffer_idx - 1, left_piece);
            self.pieces.insert(buffer_idx, new_piece);
            self.pieces.insert(buffer_idx + 1, right_piece);
        }
        Ok(())
    }

    pub fn create_text(&mut self) {
        self.text = "".to_string();
        for piece in self.pieces.iter() {
            let source = piece.source;
            let buffer = if source == 0 {
                &self.original
            } else {
                &self.add
            };
            let t = &buffer[piece.start..piece.start + piece.length];
            self.text += t;
        }
    }
}

use core::fmt;
use std::io;

pub struct Piece {
    pub start: usize,
    pub length: usize,
    pub source: usize, // 0 -> original, 1 -> add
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

impl PieceTable {
    // first number is the index of the piece in the piece table, second number is the index RELATIVE to the length of the piece table.
    // e.g. if the piece table spans 15-25 and is at index 2 in the piece table, and i pass 17 to this function, i will get back
    // (2, 2).
    pub fn get_piece_buffer_index(&self, index: usize) -> Result<(usize, usize), PieceTableError> {
        let mut last = 0;
        let mut curr: usize;

        for (i, piece) in self.pieces.iter().enumerate() {
            curr = last + piece.length;
            if index <= curr && index >= last {
                return Ok((i, index - last));
            }
            last += piece.length;
        }

        return Err(PieceTableError::IndexOutOfBounds { index: index });
    }

    pub fn remove_piece(&mut self, index: usize) -> Result<(), PieceTableError> {
        let (buffer_idx, relative_idx) = self.get_piece_buffer_index(index)?;

        let affected_piece = &self.pieces[buffer_idx]; // not sure if this means i have consumed the piece or not
        let affected_source = affected_piece.source;
        let total_len = affected_piece.length;

        let left_piece = Piece {
            // there is probably a way to do this in place
            start: affected_piece.start,
            length: relative_idx - 1,
            source: affected_source,
        };

        let right_piece = Piece {
            start: affected_piece.start + relative_idx - 1,
            length: total_len - relative_idx,
            source: affected_source,
        };

        self.pieces.remove(buffer_idx);
        self.pieces.insert(buffer_idx, left_piece);
        self.pieces.insert(buffer_idx + 1, right_piece);

        Ok(())
    }

    // naive implementation of the piece table, going character by character
    pub fn insert_piece(&mut self, index: usize, c: &str) -> Result<(), PieceTableError> {
        let insert_start = self.add.len();
        self.add += &c.to_string();
        let (buffer_idx, relative_idx) = self.get_piece_buffer_index(index)?;

        let affected_piece = &self.pieces[buffer_idx]; // not sure if this means i have consumed the piece or not
        let affected_source = affected_piece.source;
        let total_len = affected_piece.length;

        let left_piece = Piece {
            // there is probably a way to do this in place
            start: affected_piece.start,
            length: relative_idx,
            source: affected_source,
        };

        let new_piece = Piece {
            start: insert_start,
            length: c.len(),
            source: 1, // always added
        };

        let right_piece = Piece {
            start: affected_piece.start + relative_idx,
            length: total_len - relative_idx,
            source: affected_source,
        };

        self.pieces.remove(buffer_idx);
        self.pieces.insert(buffer_idx, left_piece);
        self.pieces.insert(buffer_idx + 1, new_piece);
        self.pieces.insert(buffer_idx + 2, right_piece);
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

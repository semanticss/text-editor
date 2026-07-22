mod piecetable;
use crossterm::{
    cursor::{self, MoveTo},
    event::{Event, KeyCode, read},
    execute, queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};
use piecetable::{Piece, PieceTable};
use std::io::{self, Write};

fn clear_screen() -> io::Result<()> {
    let mut stdout = io::stdout();
    execute!(stdout, Clear(ClearType::All))?;
    Ok(())
}

fn render(piecetable: &mut PieceTable, row: usize, col: usize) -> io::Result<()> {
    let mut stdout = io::stdout();
    clear_screen()?;
    piecetable.create_text();
    queue!(stdout, MoveTo(0, 0))?;
    queue!(stdout, Print(&piecetable.text))?;
    queue!(stdout, MoveTo(col as u16, row as u16))?;
    stdout.flush()?;
    Ok(())
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout();
    let mut col: usize = 0;
    let mut row: usize = 0;
    let mut piecetable: PieceTable = PieceTable {
        text: "".to_string(),
        original: " ".to_string(),
        add: " ".to_string(),
        pieces: vec![Piece {
            start: 0,
            length: 1,
            source: 0,
        }],
    };

    let mut piecetable_pos = 0;

    execute!(stdout, Clear(ClearType::All))?;
    execute!(stdout, cursor::SetCursorStyle::BlinkingBar)?;
    enable_raw_mode()?;

    loop {
        match read()? {
            Event::Key(key_event) => match key_event.code {
                KeyCode::Up => {
                    if row > 0 {
                        row -= 1;
                    }
                }

                KeyCode::Down => {
                    row += 1;
                }

                KeyCode::Left => {
                    // should not be able to go down if a line is not there
                    let (total_cols, _) = size()?;
                    if col > 0 {
                        piecetable_pos -= 1;
                        col -= 1;
                    } else if col == 0 && row != 0 {
                        piecetable_pos -= 1;
                        col = total_cols as usize - 1;
                        row -= 1;
                    }
                }

                KeyCode::Backspace => {
                    if col == 0 && row == 0 {
                    } else {
                        let (total_cols, _) = size()?;
                        piecetable.remove_piece(piecetable_pos)?;
                        piecetable_pos -= 1;

                        if col == 0 {
                            row -= 1;
                            col = total_cols as usize;
                        } else {
                            col -= 1;
                        }
                    }
                }

                KeyCode::Enter => {
                    piecetable.insert_piece(piecetable_pos, "\r")?;
                    piecetable_pos += 1;
                    piecetable.insert_piece(piecetable_pos, "\n")?;
                    piecetable_pos += 1;
                    row += 1;
                    col = 0;
                }

                KeyCode::Right => {
                    let (total_cols, _) = size()?;
                    if col < total_cols as usize {
                        piecetable_pos += 1;
                        col += 1;
                    } else if col == total_cols as usize {
                        piecetable_pos += 1;
                        row += 1;
                        col = 0;
                    }
                }

                KeyCode::Char('q') => break,

                KeyCode::Char(c) => {
                    let insert = c.to_string();
                    piecetable.insert_piece(piecetable_pos, insert.as_str())?;
                    piecetable_pos += 1;
                    col += 1;
                }

                _ => (),
            },
            _ => (),
        }
        render(&mut piecetable, row, col)?;
    }

    disable_raw_mode()?;
    stdout.flush()?;
    Ok(())
}

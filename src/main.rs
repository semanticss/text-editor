mod piecetable;
use crossterm::{
    cursor::MoveTo,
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

    execute!(stdout, Clear(ClearType::All))?;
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
                    let (total_cols, _) = size()?;
                    if col > 0 {
                        col -= 1;
                    } else if col == 0 && row != 0 {
                        col = total_cols as usize - 1;
                        row -= 1;
                    }
                }

                KeyCode::Right => {
                    let (total_cols, _) = size()?;
                    if col < total_cols as usize {
                        col += 1;
                    } else if col == total_cols as usize {
                        row += 1;
                        col = 0;
                    }
                }

                KeyCode::Char('q') => break,

                KeyCode::Char(c) => {
                    piecetable.insert_character(col, c)?;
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

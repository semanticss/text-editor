mod cursor_logic;
mod piecetable;
use crossterm::{
    cursor::{MoveTo, SetCursorStyle},
    event::{
        DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind, read,
    },
    execute, queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};
use cursor_logic::Cursor;
use piecetable::{Piece, PieceTable};
use std::io::{self, Write};

fn clear_screen() -> io::Result<()> {
    let mut stdout = io::stdout();
    execute!(stdout, Clear(ClearType::All))?;
    Ok(())
}

fn render(piecetable: &mut PieceTable, cursor: &Cursor) -> io::Result<()> {
    let mut stdout = io::stdout();
    clear_screen()?;
    piecetable.create_text();
    queue!(stdout, MoveTo(0, 0))?;
    queue!(stdout, Print(&piecetable.text))?;
    queue!(stdout, MoveTo(cursor.col as u16, cursor.row as u16))?;
    stdout.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stdout = io::stdout();
    let mut piecetable = PieceTable::default();
    let mut cursor = Cursor::default();

    let mut piecetable_pos = 0;

    execute!(stdout, Clear(ClearType::All))?;
    // execute!(stdout, EnableMouseCapture)?;
    execute!(stdout, SetCursorStyle::BlinkingBar)?;
    enable_raw_mode()?;

    loop {
        match read()? {
            Event::Key(key_event) => match key_event.code {
                KeyCode::Up => {}

                KeyCode::Down => {
                    cursor.get_cursor_pos_on_down_arrow(&piecetable)?;
                }

                KeyCode::Left => {
                    // should not be able to go down if a line is not there
                    cursor.get_cursor_pos_on_left_arrow(&piecetable)?;
                }

                KeyCode::Right => {
                    cursor.get_cursor_pos_on_right_arrow(&piecetable)?;
                }

                KeyCode::Enter => {
                    piecetable.insert_piece(piecetable_pos, "\r")?;
                    piecetable_pos += 1;
                    piecetable.insert_piece(piecetable_pos, "\n")?;
                    piecetable_pos += 1;
                    cursor.row += 1;
                    cursor.col = 0;
                }

                KeyCode::Char('q') => break,

                KeyCode::Char(c) => {
                    // todo: change cursor data on character addition
                    let insert = c.to_string();
                    piecetable.insert_piece(piecetable_pos, insert.as_str())?;
                    piecetable_pos += 1;
                    cursor.col += 1;
                }

                _ => (),
            },
            _ => (),
        }
        render(&mut piecetable, &cursor)?;
    }

    execute!(stdout, DisableMouseCapture)?;
    disable_raw_mode()?;
    stdout.flush()?;
    Ok(())
}

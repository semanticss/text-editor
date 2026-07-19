use crossterm::{
    cursor::{MoveDown, MoveLeft, MoveRight, MoveTo, MoveUp},
    event::{Event, KeyCode, KeyEvent, KeyModifiers, read},
    execute, queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};
use std::fs;
use std::io::{self, Write};

fn clear_screen() -> io::Result<()> {
    let mut stdout = io::stdout();
    execute!(stdout, Clear(ClearType::All))?;
    Ok(())
}

fn render(lines: &[String], row: usize, col: usize) -> io::Result<()> {
    let mut stdout = io::stdout();
    execute!(stdout, Clear(ClearType::All))?;

    let mut y: u16 = 0;
    let (total_cols, total_rows) = size()?;
    queue!(stdout, MoveTo(0, 0))?;

    for (i, line) in lines.iter().enumerate() {
        if i == 0 {
            queue!(stdout, Print(line))?;
            queue!(stdout, MoveTo(0, y))?;
            y += 1;
        } else {
            queue!(stdout, Print("\n"))?;
            queue!(stdout, Print(line))?;
            queue!(stdout, MoveTo(0, y))?;
            y += 1;
        }
    }

    queue!(stdout, MoveTo(col as u16, row as u16))?;
    stdout.flush()?;
    Ok(())
}

fn main() -> io::Result<()> {
    // the main function will return a result
    let mut stdout = io::stdout(); // create a variable that is a handle to the standard output
    let mut lines: Vec<String> = vec!["".to_string()];
    let mut row: usize = 0;
    let mut col: usize = 0;
    let (total_cols, total_rows) = size()?;

    execute!(stdout, Clear(ClearType::All))?;
    enable_raw_mode()?;

    loop {
        match read()? {
            Event::Key(KeyEvent {
                code: KeyCode::Down,
                ..
            }) => queue!(stdout, MoveDown(1))?,
            Event::Key(KeyEvent {
                code: KeyCode::Up, ..
            }) => queue!(stdout, MoveUp(1))?,
            Event::Key(KeyEvent {
                code: KeyCode::Right,
                ..
            }) => queue!(stdout, MoveRight(1))?,
            Event::Key(KeyEvent {
                code: KeyCode::Left,
                ..
            }) => queue!(stdout, MoveLeft(1))?,

            Event::Key(KeyEvent {
                code: KeyCode::Char('s'),
                modifiers: KeyModifiers::CONTROL,
                ..
            }) => {
                let file_content = lines.join("\n");
                fs::write("document.txt", file_content)?;
            }

            Event::Key(KeyEvent {
                code: KeyCode::Char('q'),
                ..
            }) => break,

            Event::Key(KeyEvent {
                code: KeyCode::Char(c),
                ..
            }) => {
                if col < total_cols as usize {
                    lines[row].insert(col, c);
                    col += 1;
                } else {
                    row += 1;
                    col = 0;
                    let temp = "".to_string();
                    lines.push(temp);
                }
            }

            Event::Key(KeyEvent {
                code: KeyCode::Enter,
                ..
            }) => {
                row += 1;
                col = 0;
                let temp = "".to_string();
                lines.push(temp);
            }

            Event::Key(KeyEvent {
                code: KeyCode::Backspace,
                ..
            }) => {
                if col == 0 {
                    lines.remove(row);
                    col = lines[row - 1].len();
                    row -= 1;
                } else {
                    lines[row].remove(col - 1);
                    col -= 1;
                }
            }

            _ => (),
        }

        clear_screen()?;
        render(&lines, row, col)?;
        stdout.flush()?; // all the things in the queue, do them.
    }

    disable_raw_mode()?;
    stdout.flush()?;
    Ok(())
}

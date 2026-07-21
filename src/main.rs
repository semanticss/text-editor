use crossterm::{
    cursor::{MoveDown, MoveLeft, MoveRight, MoveTo, MoveUp},
    event::{Event, KeyCode, KeyEvent, KeyModifiers, read},
    execute, queue,
    style::Print,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};
use std::fs;
use std::io::{self, Write};
use unicode_segmentation::UnicodeSegmentation;

fn clear_screen() -> io::Result<()> {
    let mut stdout = io::stdout();
    execute!(stdout, Clear(ClearType::All))?;
    Ok(())
}

fn render(lines: &[String], row: usize, col: usize) -> io::Result<()> {
    let mut stdout = io::stdout();
    execute!(stdout, Clear(ClearType::All))?;

    let mut y: u16 = 0;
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

fn address_resizing(mut lines: Vec<String>) -> Result<(Vec<String>, usize, usize), std::io::Error> {
    let (total_cols, _) = size()?;
    let mut mods: Vec<usize> = Vec::new();
    let temp = lines.concat();
    let text: Vec<&str> = temp.graphemes(true).collect::<Vec<_>>(); // avoid slicing bytes
    for i in 0..text.len() {
        if i % (total_cols as usize) == 0 {
            mods.push(i)
        };
    }

    for (i, j) in mods.into_iter().enumerate() {
        let t = &text[j..j + 1];
        lines[i] = t.join("");
    }

    let col = lines[lines.len() - 1].len() - 1;
    let row = lines.len() - 1;
    Ok((lines, col, row))
}
fn main() -> io::Result<()> {
    let mut stdout = io::stdout();
    let mut lines: Vec<String> = vec!["".to_string()];
    let mut row: usize = 0;
    let mut col: usize = 0;

    execute!(stdout, Clear(ClearType::All))?;
    enable_raw_mode()?;

    loop {
        match read()? {
            Event::Resize(_width, _height) => {
                (lines, col, row) = address_resizing(lines)?;
            }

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
                lines[row].insert(col, c);
                col += 1;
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

        stdout.flush()?;
    }

    disable_raw_mode()?;
    stdout.flush()?;
    Ok(())
}

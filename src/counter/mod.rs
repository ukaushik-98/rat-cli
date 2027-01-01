use std::io;

use ratatui::DefaultTerminal;

#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    exit: bool,
}

impl App {
    pub fn new() -> Self {
        App {
            counter: 0,
            exit: false,
        }
    }

    pub fn run(&mut self, _terminal: &mut DefaultTerminal) -> io::Result<()> {
        Ok(())
    }
}

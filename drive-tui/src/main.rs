mod app;
mod ui;

use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};

use crate::app::App;

/// How often the UI redraws when no input arrives (for progress bars, etc.).
const TICK: Duration = Duration::from_millis(250);

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::new();

    let result = (|| -> io::Result<()> {
        while !app.should_quit {
            terminal.draw(|frame| ui::draw(frame, &app))?;

            if event::poll(TICK)?
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                app.on_key(key);
            }
        }
        Ok(())
    })();

    ratatui::restore();
    result
}

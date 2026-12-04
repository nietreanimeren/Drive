use drive_core::{Command, Player, PlayerState, Track};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::widgets::ListState;

/// Top-level tabs. Mirrors the GTK `welcome_stack` pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 2] = [Tab::Home, Tab::Settings];

    pub fn title(self) -> &'static str {
        match self {
            Tab::Home => "Home",
            Tab::Settings => "Settings",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap()
    }

    fn cycle(self) -> Tab {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }
}

pub struct App {
    player: Player,
    pub tab: Tab,
    pub queue_list: ListState,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let mut player = Player::new();
        // Placeholder tracks until a library scanner exists in drive-core.
        for name in ["first-song.flac", "second-song.mp3", "third-song.ogg"] {
            player.handle(Command::Enqueue(Track::from_path(name)));
        }

        let mut queue_list = ListState::default();
        queue_list.select(Some(0));

        Self {
            player,
            tab: Tab::Home,
            queue_list,
            should_quit: false,
        }
    }

    pub fn state(&self) -> PlayerState {
        self.player.state()
    }

    /// Translate a key into either a UI action or a drive-core `Command`.
    pub fn on_key(&mut self, key: KeyEvent) {
        let cmd = match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
                None
            }
            KeyCode::Tab => {
                self.tab = self.tab.cycle();
                None
            }
            KeyCode::Char(' ') => Some(Command::TogglePlayPause),
            KeyCode::Char('s') => Some(Command::Stop),
            KeyCode::Char('n') => Some(Command::Next),
            KeyCode::Char('p') => Some(Command::Previous),
            KeyCode::Char('+') | KeyCode::Char('=') => {
                Some(Command::SetVolume(self.state().volume + 0.05))
            }
            KeyCode::Char('-') => Some(Command::SetVolume(self.state().volume - 0.05)),
            KeyCode::Down | KeyCode::Char('j') => {
                self.queue_list.select_next();
                None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.queue_list.select_previous();
                None
            }
            KeyCode::Enter => self.queue_list.selected().map(Command::Select),
            _ => None,
        };

        if let Some(cmd) = cmd {
            self.player.handle(cmd);
        }
    }
}

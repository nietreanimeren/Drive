use std::time::Duration;

use crate::library::Track;
use crate::queue::Queue;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Play,
    Pause,
    TogglePlayPause,
    Stop,
    Next,
    Previous,
    Select(usize),
    Enqueue(Track),
    /// 0.0..=1.0
    SetVolume(f32),
    Seek(Duration),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaybackStatus {
    #[default]
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub status: PlaybackStatus,
    pub current: Option<Track>,
    pub current_index: Option<usize>,
    pub queue: Vec<Track>,
    pub volume: f32,
    pub position: Duration,
}

#[derive(Debug)]
pub struct Player {
    queue: Queue,
    status: PlaybackStatus,
    volume: f32,
    position: Duration,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            queue: Queue::default(),
            status: PlaybackStatus::Stopped,
            volume: 0.8,
            position: Duration::ZERO,
        }
    }
}

impl Player {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Play => {
                if self.queue.current().is_some() {
                    self.status = PlaybackStatus::Playing;
                }
            }
            Command::Pause => {
                if self.status == PlaybackStatus::Playing {
                    self.status = PlaybackStatus::Paused;
                }
            }
            Command::TogglePlayPause => match self.status {
                PlaybackStatus::Playing => self.handle(Command::Pause),
                _ => self.handle(Command::Play),
            },
            Command::Stop => {
                self.status = PlaybackStatus::Stopped;
                self.position = Duration::ZERO;
            }
            Command::Next => {
                self.queue.skip_forward();
                self.position = Duration::ZERO;
            }
            Command::Previous => {
                self.queue.skip_back();
                self.position = Duration::ZERO;
            }
            Command::Select(i) => {
                self.queue.select(i);
                self.position = Duration::ZERO;
                self.status = PlaybackStatus::Playing;
            }
            Command::Enqueue(track) => self.queue.push(track),
            Command::SetVolume(v) => self.volume = v.clamp(0.0, 1.0),
            Command::Seek(pos) => self.position = pos,
        }
    }

    pub fn state(&self) -> PlayerState {
        PlayerState {
            status: self.status,
            current: self.queue.current().cloned(),
            current_index: self.queue.current_index(),
            queue: self.queue.tracks().to_vec(),
            volume: self.volume,
            position: self.position,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_requires_a_track() {
        let mut p = Player::new();
        p.handle(Command::Play);
        assert_eq!(p.state().status, PlaybackStatus::Stopped);

        p.handle(Command::Enqueue(Track::from_path("song.flac")));
        p.handle(Command::TogglePlayPause);
        assert_eq!(p.state().status, PlaybackStatus::Playing);
        p.handle(Command::TogglePlayPause);
        assert_eq!(p.state().status, PlaybackStatus::Paused);
    }

    #[test]
    fn volume_is_clamped() {
        let mut p = Player::new();
        p.handle(Command::SetVolume(3.0));
        assert_eq!(p.state().volume, 1.0);
    }
}

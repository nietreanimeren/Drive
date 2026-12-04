use crate::library::Track;

#[derive(Debug, Default, Clone)]
pub struct Queue {
    tracks: Vec<Track>,
    current: Option<usize>,
}

impl Queue {
    pub fn push(&mut self, track: Track) {
        self.tracks.push(track);
        if self.current.is_none() {
            self.current = Some(0);
        }
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    pub fn current(&self) -> Option<&Track> {
        self.current.and_then(|i| self.tracks.get(i))
    }

    pub fn select(&mut self, index: usize) -> Option<&Track> {
        if index < self.tracks.len() {
            self.current = Some(index);
        }
        self.current()
    }

    pub fn skip_forward(&mut self) -> Option<&Track> {
        let i = self.current?;
        if i + 1 < self.tracks.len() {
            self.current = Some(i + 1);
        }
        self.current()
    }

    pub fn skip_back(&mut self) -> Option<&Track> {
        let i = self.current?;
        self.current = Some(i.saturating_sub(1));
        self.current()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_stay_in_bounds() {
        let mut q = Queue::default();
        q.push(Track::from_path("a.mp3"));
        q.push(Track::from_path("b.mp3"));
        assert_eq!(q.current().unwrap().title, "a");
        assert_eq!(q.skip_forward().unwrap().title, "b");
        assert_eq!(q.skip_forward().unwrap().title, "b");
        assert_eq!(q.skip_back().unwrap().title, "a");
        assert_eq!(q.skip_back().unwrap().title, "a");
    }
}

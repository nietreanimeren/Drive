use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::{Block, Paragraph};

use crate::app::App;

pub fn draw(frame: &mut Frame, area: Rect, _app: &App) {
    frame.render_widget(
        Paragraph::new("Settings (coming soon)").block(Block::bordered().title(" Settings ")),
        area,
    );
}

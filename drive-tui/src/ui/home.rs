use drive_core::PlaybackStatus;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Gauge, List, ListItem, Paragraph};

use crate::app::App;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let state = app.state();

    let [queue_area, now_playing_area, volume_area] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(3),
        Constraint::Length(3),
    ])
    .areas(area);

    let items: Vec<ListItem> = state
        .queue
        .iter()
        .enumerate()
        .map(|(i, track)| {
            let marker = if Some(i) == state.current_index {
                "♪ "
            } else {
                "  "
            };
            ListItem::new(format!("{marker}{}", track.display_name()))
        })
        .collect();

    let list = List::new(items)
        .block(Block::bordered().title(" Queue "))
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED));
    frame.render_stateful_widget(list, queue_area, &mut app.queue_list.clone());

    let status = match state.status {
        PlaybackStatus::Playing => "▶ Now Playing:",
        PlaybackStatus::Paused => "⏸ Paused:",
        PlaybackStatus::Stopped => "⏹ Stopped",
    };
    let title = state
        .current
        .filter(|_| state.status != PlaybackStatus::Stopped)
        .map(|t| t.display_name())
        .unwrap_or_default();
    frame.render_widget(
        Paragraph::new(format!("{status} {title}")).block(Block::bordered()),
        now_playing_area,
    );

    let volume = Gauge::default()
        .block(Block::bordered().title(" Volume "))
        .gauge_style(Style::new().fg(Color::Cyan))
        .ratio(state.volume as f64);
    frame.render_widget(volume, volume_area);
}

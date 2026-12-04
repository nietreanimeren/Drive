mod home;
mod settings;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Tabs};

use crate::app::{App, Tab};

pub fn draw(frame: &mut Frame, app: &App) {
    let [tabs_area, body_area, help_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let tabs = Tabs::new(Tab::ALL.iter().map(|t| t.title()))
        .block(Block::bordered().title(" Drive "))
        .select(app.tab.index())
        .highlight_style(Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD));
    frame.render_widget(tabs, tabs_area);

    match app.tab {
        Tab::Home => home::draw(frame, body_area, app),
        Tab::Settings => settings::draw(frame, body_area, app),
    }

    let help = Line::from(
        " q quit · Tab switch · ␣ play/pause · s stop · n/p next/prev · ↑↓ select · Enter play · +/- volume",
    )
    .style(Style::new().fg(Color::DarkGray));
    frame.render_widget(Paragraph::new(help), help_area);
}

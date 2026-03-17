use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Widget, Wrap},
};
use std::time::{Duration, Instant};
use tracing::info;

#[derive(Debug)]
pub struct Popup {
    message: PopupMessage,
    duration: Duration,
    start_time: Option<Instant>,
    visible: bool,
}

#[derive(Debug)]
pub enum PopupMessage {
    String(String),
    Lines(Vec<Line<'static>>),
}

impl From<String> for PopupMessage {
    fn from(s: String) -> Self {
        PopupMessage::String(s)
    }
}

impl From<&'static str> for PopupMessage {
    fn from(s: &str) -> Self {
        PopupMessage::String(s.to_string())
    }
}

impl From<Vec<Line<'static>>> for PopupMessage {
    fn from(lines: Vec<Line<'static>>) -> Self {
        PopupMessage::Lines(lines)
    }
}

impl Default for Popup {
    fn default() -> Self {
        Self {
            message: String::new().into(),
            duration: Duration::from_secs(3),
            start_time: None,
            visible: false,
        }
    }
}

impl Popup {
    pub fn new(message: impl Into<PopupMessage>, duration: Duration) -> Self {
        Self {
            message: message.into(),
            duration,
            start_time: None,
            visible: false,
        }
    }

    pub fn new_with_lines(lines: Vec<Line<'static>>, duration: Duration) -> Self {
        Self {
            message: PopupMessage::from(lines),
            duration,
            start_time: None,
            visible: false,
        }
    }

    pub fn show(&mut self) {
        self.start_time = Some(Instant::now());
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.start_time = None;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn is_expired(&self) -> bool {
        if let Some(start_time) = self.start_time {
            start_time.elapsed() >= self.duration
        } else {
            true
        }
    }

    pub async fn update(&mut self) {
        if self.visible && self.is_expired() {
            self.hide();
        }
    }

    pub fn set_message(&mut self, message: String) {
        self.message = PopupMessage::from(message);
    }

    pub fn set_duration(&mut self, duration: Duration) {
        self.duration = duration;
    }

    pub fn set_message_lines(&mut self, lines: Vec<Line<'static>>) {
        self.message = PopupMessage::from(lines);
    }

    pub fn area_from(&self, area: Rect) -> Rect {
        let popup_width = 60.min(area.width);
        let popup_height = 5.min(area.height);
        let popup_x = (area.width - popup_width) / 2;
        let popup_y = (area.height - popup_height) / 2;
        let popup_area = Rect::new(popup_x, popup_y, popup_width, popup_height);
        popup_area
    }
}

impl Widget for &Popup {
    fn render(self, area: Rect, buf: &mut Buffer) {
        info!("popup state {:?}", self);
        if !self.visible {
            return;
        }

        let block = Block::bordered()
            .title(" Info ")
            .title_style(Style::new().fg(Color::Green).add_modifier(Modifier::BOLD))
            .border_style(Style::new().fg(Color::Green))
            .style(Style::new().on_black());

        let text = match &self.message {
            PopupMessage::String(s) => {
                vec![Line::from(Span::styled(
                    s,
                    Style::new()
                        .fg(Color::Red)
                        .add_modifier(Modifier::BOLD)
                        .on_black(),
                ))]
            }
            PopupMessage::Lines(lines) => lines.clone(),
        };

        Paragraph::new(text)
            .centered()
            .block(block)
            .wrap(Wrap { trim: false })
            //.style(Style::new().on_black())
            .render(self.area_from(area), buf);
    }
}

use ratatui::widgets::Clear;
use serde::Deserialize;
use std::env;
use std::thread;
use std::time::Duration;
use tracing::warn;

use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    DefaultTerminal,
    Frame,
    //buffer::Buffer,
    layout::{Constraint, Layout},
    style::Stylize,
    text::Line,
    widgets::Paragraph,
};

use crate::api;
use crate::device::DeviceModel;
use crate::event_handler;
use crate::event_handler::EventHandler;
use crate::player_widget::Player;
use crate::popup::Popup;
use crate::sources_widget::Sources;
use crate::utils;

#[allow(unused)]
#[derive(Debug)]
pub struct App {
    ip: String,
    port: u16,
    api: api::Api,
    app_state: AppState,
    // info
    //frame: Frame,
    player: Player,
    sources: Sources,
    popup: Popup,
    //
    device_model: Option<DeviceModel>,
    exit: bool, // default false (0)
}

#[derive(Debug, Deserialize)]
enum AppState {
    ONLINE,
    //OFFLINE = 2,
    UNKNOWN,
}

impl Default for App {
    fn default() -> Self {
        let ip = env::var("EVERSOLO_IP").expect("Missing env EVERSOLO_IP address");
        let port = utils::parse_env("EVERSOLO_PORT").unwrap_or(9529);
        // Todo : handle error
        let api = api::Api::new(&ip, &port.to_string(), Duration::from_millis(800)).unwrap();

        // DO NOT USE ..Default::default()
        // to complete remaining values => infinite calling loop :(
        return Self {
            ip,
            port,
            api,
            player: Player::default(),
            sources: Sources::default(),
            popup: Popup::default(),
            app_state: AppState::UNKNOWN,
            device_model: None,
            exit: false,
        };
    }
}

impl App {
    pub async fn new(ip: String, port: u16) -> Self {
        let mut state: AppState = AppState::ONLINE;
        let mut device_model: Option<DeviceModel> = None;
        // Todo : handle error
        let api = match api::Api::new(&ip, &port.to_string(), Duration::from_millis(1_000)) {
            Ok(api) => api,
            Err(e) => {
                // Show error popup for API initialization failure
                let mut app = Self::default();
                app.show_error(format!("API initialization failed: {}", e));
                return app;
            }
        };

        match api.get_model().await {
            Ok(model) => {
                device_model = Some(model);
            }
            Err(e) => {
                warn!("Cant get device model {:?}", e);
                state = AppState::UNKNOWN;
            }
        }

        match state {
            AppState::UNKNOWN => {
                let mut app = Self::default();
                app.show_error("Device not available".to_string());
                app
            }
            _ => {
                let mut player = Player::default();
                if let Err(e) = player.update(&api).await {
                    warn!("Cant update player: {:?}", e);
                    player = Player::default(); // Fallback to default
                }

                let mut sources = Sources::default();
                if let Err(e) = sources.update(&api).await {
                    warn!("Cant update sources: {:?}", e);
                    sources = Sources::default(); // Fallback to default
                }

                Self {
                    ip,
                    port,
                    api,
                    player,
                    sources,
                    popup: Popup::default(),
                    app_state: state,
                    device_model: device_model,
                    exit: false,
                }
            }
        }
    }

    // runs the applicationasync's main loop until the user quits
    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let mut events = EventHandler::new(500);

        while !self.exit {
            let event = events.next().await?;
            self.handle_events(event).await?;
            terminal.draw(|frame| self.draw(frame))?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let layout = Layout::vertical([
            Constraint::Length(5),
            Constraint::Length(4),
            Constraint::Length(1),
        ]);

        let power_instructions = Line::from(vec![
            " Quit ".into(),
            "<q> |".green().bold(),
            " Power OFF ".into(),
            "<w> | ".green().bold(),
            " Help ".into(),
            "<h> ".green().bold(),
        ]);

        let legend_text = vec![power_instructions];
        let legend = Paragraph::new(legend_text).light_blue().centered();

        let [player_area, sources_area, legend_area] = frame.area().layout(&layout);
        // let player = player_widget::Player::default();
        // let sources = sources_widget::Sources::default();
        frame.render_widget(&self.player, player_area);
        frame.render_widget(&self.sources, sources_area);
        frame.render_widget(legend, legend_area);

        // Render popup if visible
        if self.popup.is_visible() {
            // removes background on the popup area
            frame.render_widget(Clear, self.popup.area_from(frame.area()));
            frame.render_widget(&self.popup, frame.area());
        }
    }

    async fn handle_events(&mut self, event: event_handler::Event) -> Result<()> {
        match event {
            event_handler::Event::Key(key_event) => {
                if let Err(e) = self.handle_key_event(key_event).await {
                    self.show_error(format!("Error: {}", e));
                }
            }
            event_handler::Event::Tick => {
                self.popup.update().await;
                if let Err(e) = self.player.update(&self.api).await {
                    self.show_error(format!("Player update error: {}", e));
                }
                if self.sources.is_auto_updating() {
                    if let Err(e) = self.sources.update_if_needed(&self.api).await {
                        self.show_error(format!("Sources update error: {}", e));
                    }
                }
            }
            event_handler::Event::Quit => self.exit = true,
            event_handler::Event::Error => {
                self.show_error("Error in event processing".to_string());
            }
        }
        Ok(())
    }

    async fn show_help(&mut self) -> Result<()> {
        let io_instructions = Line::from(vec![
            " Input ".into(),
            "<i> |".green().bold(),
            " Output ".into(),
            "<o> |".green().bold(),
            " Screen ".into(),
            "<s> ".green().bold(),
        ]);
        let player_instructions = Line::from(vec![
            " Play/Pause ".into(),
            "<SPACE> |".green().bold(),
            " Next ".into(),
            "<n> |".green().bold(),
            " Player ".into(),
            "<p> ".green().bold(),
        ]);
        let sound_instructions = Line::from(vec![
            " Mute ".into(),
            "<m> |".green().bold(),
            " Vol+ ".into(),
            "<UP> |".green().bold(),
            " Vol- ".into(),
            "<DOWN> ".green().bold(),
        ]);

        self.show_popup(
            vec![player_instructions, io_instructions, sound_instructions],
            std::time::Duration::from_secs(3),
        );
        Ok(())
    }

    async fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<()> {
        match key_event.code {
            KeyCode::Char('h') => self.show_help().await?,
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('c') => {
                if key_event.modifiers.contains(KeyModifiers::CONTROL) {
                    self.exit()
                }
            }
            //KeyCode::Char('r') => self.refresh().await?,
            KeyCode::Char('w') => {
                if let Err(_) = self.power_on_off().await {
                    self.show_error("Power off error".to_string());
                }
            }

            KeyCode::Char('m') => {
                if let Err(_) = self.mute().await {
                    self.show_error("Mute error".to_string());
                }
            }
            KeyCode::Up => {
                if let Err(_) = self.volume_up().await {
                    self.show_error("Volume up error".to_string());
                }
            }
            KeyCode::Down => {
                if let Err(_) = self.volume_down().await {
                    self.show_error("Volume down error".to_string());
                }
            }

            KeyCode::Char('s') => {
                if let Err(_) = self.toggle_screen().await {
                    self.show_error("Screen toggle error".to_string());
                }
            }

            KeyCode::Char('i') => {
                if let Err(_) = self.change_input_source().await {
                    self.show_error("Input source error".to_string());
                }
            }
            KeyCode::Char('o') => {
                if let Err(_) = self.change_output_source().await {
                    self.show_error("Output source error".to_string());
                }
            }
            KeyCode::Char(' ') => {
                if let Err(_) = self.play_or_pause().await {
                    self.show_error("Play/Pause error".to_string());
                }
            }

            KeyCode::Char('p') => {
                if let Err(_) = self.change_player().await {
                    self.show_error("Player change error".to_string());
                }
            }
            KeyCode::Char('n') => {
                if let Err(_) = self.play_next().await {
                    self.show_error("Next track error".to_string());
                }
            }

            _ => {}
        }
        // to avoid too many keystrokes/events per second
        thread::sleep(Duration::from_millis(5));
        Ok(())
    }

    //
    // async fn refresh(&mut self) -> Result<()> {
    //     info!("refresh");
    //     self.player.update(&self.api).await?;
    //     self.sources.update(&self.api).await?;
    //     Ok(())
    // }

    fn exit(&mut self) {
        self.exit = true;
    }

    async fn power_on_off(&mut self) -> Result<()> {
        let _ = self.api.power_off().await;
        self.exit = true;
        Ok(())
    }

    // TODO faire une macro ...
    async fn mute(&mut self) -> Result<()> {
        self.player.mute(&self.api).await
    }

    async fn volume_up(&mut self) -> Result<()> {
        self.player.volume_up(&self.api).await
    }

    async fn volume_down(&mut self) -> Result<()> {
        self.player.volume_down(&self.api).await
    }

    async fn toggle_screen(&mut self) -> Result<()> {
        self.api.toggle_screen().await
    }

    async fn change_input_source(&mut self) -> Result<()> {
        self.sources.change_input(&self.api).await
    }

    async fn change_output_source(&mut self) -> Result<()> {
        self.sources.change_output(&self.api).await
    }

    async fn play_or_pause(&mut self) -> Result<()> {
        self.player.play_or_pause(&self.api).await
    }

    async fn play_next(&mut self) -> Result<()> {
        self.player.play_next(&self.api).await
    }

    async fn change_player(&mut self) -> Result<()> {
        self.player.change_player(&self.api).await
    }

    pub fn show_popup(
        &mut self,
        message: impl Into<crate::popup::PopupMessage>,
        duration: std::time::Duration,
    ) {
        self.popup = Popup::new(message, duration);
        self.popup.show();
    }

    pub fn show_error(&mut self, message: String) {
        self.show_popup(message, std::time::Duration::from_secs(3));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    //use ratatui::style::Style;

    // #[test]
    // fn render() {
    //     let app = App::default();
    //     let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));

    //     app.render(buf.area, &mut buf);

    //     let mut expected = Buffer::with_lines(vec![
    //         "┏━━━━━━━━━━━━━ Counter App Tutorial ━━━━━━━━━━━━━┓",
    //         "┃                    Value: 0                    ┃",
    //         "┃                                                ┃",
    //         "┗━ Decrement <Left> Increment <Right> Quit <Q> ━━┛",
    //     ]);
    //     let title_style = Style::new().bold();
    //     let counter_style = Style::new().yellow();
    //     let key_style = Style::new().blue().bold();
    //     expected.set_style(Rect::new(14, 0, 22, 1), title_style);
    //     expected.set_style(Rect::new(28, 1, 1, 1), counter_style);
    //     expected.set_style(Rect::new(13, 3, 6, 1), key_style);
    //     expected.set_style(Rect::new(30, 3, 7, 1), key_style);
    //     expected.set_style(Rect::new(43, 3, 4, 1), key_style);

    //     assert_eq!(buf, expected);
    // }

    #[test]
    fn test_app_default() {
        unsafe {
            env::set_var("EVERSOLO_IP", "1.1.2.2");
            env::set_var("EVERSOLO_PORT", "22");
        }
        let app = App::default();
        //println!("{:?}", app);
        assert_eq!(app.ip, "1.1.2.2".to_string());
        assert_eq!(app.port, 22);
        assert_eq!(app.exit, false);
        assert!(!app.ip.is_empty())
    }

    #[test]
    #[should_panic]
    fn test_app_default_missing_ip() {
        unsafe {
            env::remove_var("EVERSOLO_IP");
        }
        let _ = App::default();
        //println!("{:?}", app);
    }
}

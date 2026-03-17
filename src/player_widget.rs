use ratatui::style::{Color, Modifier};
use ratatui::text::Span;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};
use tracing::{debug, error, trace, warn};

use color_eyre::eyre::bail;
use color_eyre::Result;

use crate::{
    api::Api,
    device::{DeviceState, PlayInfo},
};

use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
#[repr(u8)]
enum PlayerState {
    IDLE = 0,
    PLAYING = 3,
    PAUSED = 4,
    UNAVAILABLE = 5,
    UNKNOWN = 9,
}

impl From<u8> for PlayerState {
    fn from(orig: u8) -> Self {
        match orig {
            0 => return PlayerState::IDLE,
            3 => return PlayerState::PLAYING,
            4 => return PlayerState::PAUSED,
            5 => return PlayerState::UNAVAILABLE,
            _ => return PlayerState::UNKNOWN,
        }
    }
}

#[derive(Debug)]
pub struct Player {
    state: PlayerState,
    device_state: Option<DeviceState>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            state: PlayerState::UNKNOWN,
            device_state: None,
        }
    }
}

impl Player {
    // fn new() -> Self {
    //     Self {
    //         counter: 0,
    //         state: PlayerState::UNKNOWN,
    //         device_state: None,
    //     }
    // }

    pub async fn update(&mut self, api: &Api) -> Result<()> {
        match api.get_state().await {
            Ok(nstate) => {
                trace!("Player Update {:?}", nstate);
                self.device_state = Some(nstate);
                self.state = PlayerState::from(self.device_state.as_ref().unwrap().state);
            }

            Err(e) => warn!("Can't update device_state {:?}", e),
        }
        Ok(())
    }

    pub async fn play_or_pause(&mut self, api: &Api) -> Result<()> {
        api.play_or_pause().await
    }

    pub async fn play_next(&mut self, api: &Api) -> Result<()> {
        api.play_next().await
    }

    pub async fn volume_up(&mut self, api: &Api) -> Result<()> {
        api.volume_up().await
    }

    pub async fn volume_down(&mut self, api: &Api) -> Result<()> {
        api.volume_down().await
    }

    pub async fn mute(&mut self, api: &Api) -> Result<()> {
        api.mute().await
    }

    pub async fn change_player(&mut self, api: &Api) -> Result<()> {
        match &self.device_state {
            None => {
                error!("Cant change player as not player available");
                bail!("No player available")
            }
            Some(dstate) => {
                match &dstate.playing_music.stream_id {
                    None => api.change_to_radioparadise_player().await,
                    Some(_stream) => api.change_to_internal_player().await,
                }
            }
        }
    }

    fn get_render_playing_info(&self) -> Vec<Span<'_>> {
        let mut playing_info = vec![Span::styled(
            format!(" {:<15} {:^15} {:>15} ", "Song", "Artist", "Album"),
            Color::LightBlue,
        )];

        match self.state {
            PlayerState::PLAYING => {
                let device_state = self.device_state.as_ref().unwrap();
                // internal source
                let mut music: Box<&dyn PlayInfo> =
                    Box::new(&device_state.eversolo_play_info.eversolo_play_audio_info);

                match &device_state.volume_data.input_tag {
                    tag if tag.contains("XMOS") => {
                        // alternate source
                        music = Box::new(&device_state.playing_music);
                    }
                    _ => {}
                }

                playing_info = vec![Span::styled(
                    format!(
                        " {:<15} {:^15} {:>15} ",
                        music.song(),
                        music.artist(),
                        music.album()
                    ),
                    Color::LightBlue,
                )];
            }
            _ => {}
        }
        playing_info
    }

    fn get_render_pos_vol(&self) -> Vec<Span<'_>> {
        let volume = "Volume";
        let mut position = 0.0;

        let mut controls = vec![format!(" {:^10.3} {:^10.3}", position, volume).into()];
        match self.state {
            PlayerState::PLAYING | PlayerState::IDLE | PlayerState::PAUSED => {
                let device_state = self.device_state.as_ref().unwrap();
                // state position might be -1 ... in AirPlay mode :(
                let local_position = std::cmp::max(0, device_state.position) as f32;
                // playing info
                if device_state.duration != 0 {
                    // position
                    position = 100.0 * (local_position / device_state.duration as f32);
                }

                // position + volume
                let vol_info = &device_state.volume_data;
                let volume = (vol_info.current_volume as f32 / vol_info.max_volume as f32).ln();
                controls = vec![Span::styled(
                    format!(" %{:^10.3} {:^10.3}", position, volume),
                    Color::Gray,
                )];
            }
            _ => {}
        }
        return controls;
    }

    fn get_render_player_type(&self) -> Vec<Span<'_>> {
        // default value
        let mut player_type = vec![Span::styled(
            format!(" [{:^15}] {:^15} ", "Internal", "RadioParadise"),
            Color::Gray,
        )];

        match self.state {
            PlayerState::PLAYING | PlayerState::IDLE | PlayerState::PAUSED => {
                let device_state = self.device_state.as_ref().unwrap();
                // playing info if duration exists (i.e. not in USB mode)
                let stream_id = &device_state.playing_music.stream_id;
                if stream_id.is_some() {
                    // TODO : verify if valid in app mode (RadioParadise ...)
                    player_type = vec![Span::styled(
                        format!(" {:^15} [{:^15}]", "Internal", stream_id.clone().unwrap()),
                        Color::Gray,
                    )];
                } // end if
            }

            _ => {} // let default untouched
        }
        return player_type;
    }
}

// impl Default for Player {
//     fn default() -> Self {
//         Self {
//             state: PlayerState::UNAVAILABLE,
//             counter: 0,
//         }
//     }
// }

impl Widget for &Player {
    fn render(self, area: Rect, buf: &mut Buffer) {
        debug!("Render");

        // let layout = Layout::vertical([Constraint::Min(4), Constraint::Min(1)]);
        // info!("Player Area {}", area);
        // let [info_area, gauge_area] = area.layout(&layout);
        // info!("info {} / gauge {}", info_area, gauge_area);

        let title = Line::from(vec![
            Span::styled(" Player ", Modifier::BOLD),
            //            format!("({:?}) ", self.state).into(),
        ]);
        let block = Block::bordered()
            .title(title.left_aligned())
            .border_set(border::THICK);

        // let line_gauge = LineGauge::default()
        //     .block(Block::bordered().title("Progress"))
        //     .filled_style(Style::new().green().on_black().bold())
        //     .filled_symbol(line::THICK_HORIZONTAL)
        //     .ratio(0.4);

        let playing_info = self.get_render_playing_info();
        let controls = self.get_render_pos_vol();
        let player_type = self.get_render_player_type();

        let text = vec![
            Line::from(playing_info),
            Line::from(controls),
            Line::from(player_type),
            /*Line::from(vec![
                "seek ".into(),
                format!(" counter {}", self.counter).into(),
            ]), // */
        ];

        Paragraph::new(text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

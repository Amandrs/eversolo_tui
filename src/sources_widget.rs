use color_eyre::Result;
use color_eyre::eyre::bail;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};
use serde::Deserialize;
use tracing::{debug, error, info, trace, warn};

use crate::{api::Api, source};

#[derive(Debug, Deserialize)]
enum SourcesState {
    AVAILABLE,
    UNAVAILABLE,
}

#[derive(Debug)]
pub struct Sources {
    state: SourcesState,
    input_output: Option<source::InputOutputList>,
    update_interval: std::time::Duration, // Configurable update interval
    is_auto_updating: bool,               // Flag to control auto-update state
    last_update: std::time::Instant,
}

impl Default for Sources {
    fn default() -> Self {
        Self {
            state: SourcesState::UNAVAILABLE,
            input_output: None,
            update_interval: std::time::Duration::from_secs(5),
            is_auto_updating: true,
            last_update: std::time::Instant::now(),
        }
    }
}

impl Sources {
    pub async fn update(&mut self, api: &Api) -> Result<()> {
        info!("Sources update");
        match api.get_input_output_sources().await {
            Ok(list) => {
                self.state = SourcesState::AVAILABLE;
                self.input_output = Some(list.clone());
                trace!("State {:?}", SourcesState::AVAILABLE);
                trace!("Input/Outputs {:?}", list);
            }
            Err(e) => {
                warn!("Can't retrieve input_output list {:?}", e);
                self.input_output = None;
                self.state = SourcesState::UNAVAILABLE;
            }
        }
        Ok(())
    }

    // conditionally update based on time elapsed
    pub async fn update_if_needed(&mut self, api: &Api) -> Result<()> {
        if self.is_auto_updating {
            let elapsed = self.last_update.elapsed();
            if elapsed >= self.update_interval {
                self.update(api).await?;
                self.last_update = std::time::Instant::now();
            }
        }
        Ok(())
    }

    pub fn start_auto_update(&mut self) {
        self.is_auto_updating = true;
    }

    pub fn stop_auto_update(&mut self) {
        self.is_auto_updating = false;
    }

    pub fn set_update_interval(&mut self, interval: std::time::Duration) {
        self.update_interval = interval;
    }

    pub fn is_auto_updating(&self) -> bool {
        self.is_auto_updating
    }

    pub async fn change_input(&mut self, api: &Api) -> Result<()> {
        match self.state {
            SourcesState::UNAVAILABLE => {
                warn!("Can't change input as player is unavailable");
                bail!("Can't change input: player unavailable");
            }
            _ => {}
        };
        let inputs = self.input_output.as_ref().unwrap();
        let nb_sources = inputs.input_data.len();
        let current_input = inputs.input_index;
        let next_index = (current_input + 1) % nb_sources;
        let next_tag = inputs.input_data.get(next_index);
        match next_tag {
            Some(input) => {
                let new_list = api.next_input(&input.tag.as_str()).await?;
                self.input_output = Some(new_list);
            }
            None => {
                error!("Bad source index provided {}", next_index);
                bail!("Bad source index");
            }
        }
        Ok(())
    }

    pub async fn change_output(&mut self, api: &Api) -> Result<()> {
        match self.state {
            SourcesState::UNAVAILABLE => {
                warn!("Can't change output as player is unavailable");
                bail!("Can't change output: player unavailable");
            }
            _ => {}
        };
        let inputs_outputs = self.input_output.as_ref().unwrap();
        let nb_sources = inputs_outputs.output_data.len();
        let current_output = inputs_outputs.output_index;
        let next_index = (current_output + 1) % nb_sources;
        let next_tag = inputs_outputs.output_data.get(next_index);
        match next_tag {
            Some(output) => {
                let new_list = api.next_output(&output.tag.as_str()).await?;
                self.input_output = Some(new_list);
            }
            None => {
                error!("Bad source index provided {}", next_index);
                bail!("Bad source index");
            }
        }
        Ok(())
    }
} // end impl

impl Widget for &Sources {
    fn render(self, area: Rect, buf: &mut Buffer) {
        debug!("Render");
        let title = Line::from(vec![
            " Sources ".bold(),
            //format!("({:?}) ", self.state).into(),
        ]);
        let block = Block::bordered()
            .title(title.left_aligned())
            .border_set(border::THICK);

        let mut inputs = vec![" NO INPUTS ".red().into()];
        let mut outputs = vec![" NO OUTPUTS ".red().into()];

        if let Some(list) = &self.input_output {
            // inputs
            inputs.clear();
            inputs.push("INPUTS : ".bold().into());
            for input in list.input_data.iter() {
                let e = format!(" {} ", input.tag);
                if input.index == list.input_index {
                    inputs.push(e.clone().green().bold().into());
                } else {
                    inputs.push(e.clone().gray().into());
                }
            }
            // outputs
            outputs.clear();
            outputs.push("OUTPUTS : ".bold().into());
            for (index, output) in list.output_data.iter().enumerate() {
                let e = format!(" {} ", output.tag);
                if index == list.output_index {
                    outputs.push(e.clone().green().bold().into());
                } else {
                    outputs.push(e.clone().gray().into());
                }
            }
        };

        let text = vec![
            Line::from(inputs), // */
            Line::from(outputs),
        ];

        Paragraph::new(text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

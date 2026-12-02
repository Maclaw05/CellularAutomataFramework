use std::time::Duration;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Paragraph, Widget, Wrap},
};

use crate::tui::app::{AppState, DELAY_STEP};

pub struct InfoWidget<'a> {
    pub state: &'a AppState,
    pub generation: u64,
    pub steps: u64,
    pub delay: Duration,
    pub save_input: Option<&'a str>,
    pub message: Option<&'a str>,
}

impl Widget for InfoWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut lines = self.status_lines();
        lines.extend(self.save_lines());
        lines.push(Line::default());
        lines.push(Line::from(" Controls".bold()));
        lines.extend(controls_lines());

        let block = Block::bordered()
            .title(" Cellular Automata ".bold())
            .border_set(border::ROUNDED);
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false })
            .render(area, buf);
    }
}

impl<'a> InfoWidget<'a> {
    fn status_lines(&self) -> Vec<Line<'static>> {
        let generation = format!("{} / {}", self.generation, self.steps);
        let delay = format!("{} ms", self.delay.as_millis());
        vec![
            Line::from(vec![" State       ".dim(), state_span(self.state)]),
            Line::from(vec![" Generation  ".dim(), generation.bold()]),
            Line::from(vec![" Delay       ".dim(), delay.bold()]),
        ]
    }

    /// The prompt while typing a file name and the result of the last save
    fn save_lines(&self) -> Vec<Line<'a>> {
        let mut lines = Vec::new();
        if let Some(input) = self.save_input {
            lines.push(Line::default());
            lines.push(Line::from(" Save as (.rle)".bold()));
            lines.push(Line::from(vec![" ".into(), input.into(), "_".slow_blink()]));
            lines.push(Line::from(" Enter save, Esc cancel".dim()));
        }
        if let Some(message) = self.message {
            lines.push(Line::default());
            lines.push(Line::from(vec![" ".into(), message.italic()]));
        }
        lines
    }
}

fn state_span(state: &AppState) -> Span<'static> {
    match state {
        AppState::Running => "Running".green().bold(),
        AppState::Paused => "Paused".yellow().bold(),
        AppState::Finished => "Finished".blue().bold(),
        AppState::SaveMode(_) => "Saving".magenta().bold(),
        AppState::Quit => "Quitting".dim(),
    }
}

fn controls_lines() -> Vec<Line<'static>> {
    let step = DELAY_STEP.as_millis();
    [
        ("Space", "pause / resume".to_string()),
        ("n", "step (when paused)".to_string()),
        ("+", format!("delay +{step} ms")),
        ("-", format!("delay -{step} ms")),
        ("Esc", "quit".to_string()),
        ("Click", "next cell state".to_string()),
        ("Ctrl+s", "save as rle".to_string()),
    ]
    .into_iter()
    .map(|(key, action)| Line::from(vec![format!(" {key:<7}").cyan().bold(), action.into()]))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::app::SaveMode;

    fn info(state: &AppState) -> InfoWidget<'_> {
        InfoWidget {
            state,
            generation: 12,
            steps: 40,
            delay: Duration::from_millis(250),
            save_input: None,
            message: None,
        }
    }

    fn render(widget: InfoWidget) -> String {
        let area = Rect::new(0, 0, 30, 24);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf);
        buf.content().iter().map(|cell| cell.symbol()).collect()
    }

    #[test]
    fn shows_the_app_data_and_controls() {
        let screen = render(info(&AppState::Paused));

        assert!(screen.contains("Paused"));
        assert!(screen.contains("Generation  12 / 40"));
        assert!(screen.contains("Delay       250 ms"));
        assert!(screen.contains("quit"));
    }

    #[test]
    fn shows_the_typed_file_name_while_saving() {
        let saving = AppState::SaveMode(SaveMode::new(AppState::Running));
        let widget = InfoWidget {
            save_input: Some("glider"),
            ..info(&saving)
        };

        let screen = render(widget);

        assert!(screen.contains("Saving"));
        assert!(screen.contains("glider_"));
    }
}

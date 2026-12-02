use std::time::Duration;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Paragraph, Widget},
};

use crate::tui::app::{AppState, DELAY_STEP};

/// The side panel: the simulation status and the key bindings
pub struct InfoWidget {
    pub(super) state: AppState,
    pub(super) generation: u64,
    pub(super) steps: u64,
    pub(super) delay: Duration,
}

impl Widget for InfoWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut lines = self.status_lines();
        lines.push(Line::default());
        lines.push(Line::from(" Controls".bold()));
        lines.extend(controls_lines());

        let block = Block::bordered()
            .title(" Cellular Automata ".bold())
            .border_set(border::ROUNDED);
        Paragraph::new(lines).block(block).render(area, buf);
    }
}

impl InfoWidget {
    fn status_lines(&self) -> Vec<Line<'static>> {
        let generation = format!("{} / {}", self.generation, self.steps);
        let delay = format!("{} ms", self.delay.as_millis());
        vec![
            Line::from(vec![" State       ".dim(), state_span(self.state)]),
            Line::from(vec![" Generation  ".dim(), generation.bold()]),
            Line::from(vec![" Delay       ".dim(), delay.bold()]),
        ]
    }
}

fn state_span(state: AppState) -> Span<'static> {
    match state {
        AppState::Running => "Running".green().bold(),
        AppState::Paused => "Paused".yellow().bold(),
        AppState::Finished => "Finished".blue().bold(),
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
        ("q", "quit".to_string()),
        ("Click", "next cell state".to_string()),
    ]
    .into_iter()
    .map(|(key, action)| Line::from(vec![format!(" {key:<7}").cyan().bold(), action.into()]))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(state: AppState) -> InfoWidget {
        InfoWidget {
            state,
            generation: 12,
            steps: 40,
            delay: Duration::from_millis(250),
        }
    }

    fn render(widget: InfoWidget) -> String {
        let area = Rect::new(0, 0, 30, 14);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf);
        (0..area.height)
            .map(|y| (0..area.width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn shows_generation_steps_and_delay() {
        let screen = render(info(AppState::Running));

        assert!(screen.contains("Generation  12 / 40"));
        assert!(screen.contains("Delay       250 ms"));
    }

    #[test]
    fn shows_the_state() {
        for (state, text) in [
            (AppState::Running, "Running"),
            (AppState::Paused, "Paused"),
            (AppState::Finished, "Finished"),
        ] {
            assert!(render(info(state)).contains(text));
        }
    }

    #[test]
    fn lists_the_controls() {
        let screen = render(info(AppState::Running));

        assert!(screen.contains("pause / resume"));
        assert!(screen.contains(&format!("delay +{} ms", DELAY_STEP.as_millis())));
        assert!(screen.contains("quit"));
    }
}

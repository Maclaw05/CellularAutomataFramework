use std::{
    io, mem,
    path::PathBuf,
    time::{Duration, Instant},
};

use cellular_automata_framework::{
    formats::rle::save_rle,
    proj_core::{Error, rule::Rule, simulation::Simulation},
};
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyModifiers,
        MouseButton, MouseEvent, MouseEventKind,
    },
    execute,
};
use ratatui::{
    DefaultTerminal,
    buffer::Buffer,
    layout::{
        Constraint::{Length, Min},
        Layout, Rect,
    },
    widgets::{StatefulWidget, Widget},
};

use crate::tui::{
    cell_view::CellView,
    grid_view::{GridView, GridViewState},
    info_widget::InfoWidget,
};

pub const DELAY_STEP: Duration = Duration::from_millis(50);

const INFO_PANEL_WIDTH: u16 = 30;

#[derive(Debug, PartialEq, Eq)]
pub enum AppState {
    Running,
    Paused,
    Finished,
    Quit,
    SaveMode(SaveMode),
}

#[derive(Debug, PartialEq, Eq)]
pub struct SaveMode {
    prev_state: Box<AppState>,
    file_name: String,
}

impl SaveMode {
    pub fn new(prev_state: AppState) -> Self {
        Self {
            prev_state: Box::new(prev_state),
            file_name: String::new(),
        }
    }
}

pub struct App<C: CellView, R: Rule<C>> {
    state: AppState,
    simulation: Simulation<C, R>,
    delay: Duration,
    steps: u64,
    grid_view_state: GridViewState,
    /// Result of the last save
    message: Option<String>,
    /// For rle serialization
    rule_name: String,
}

impl<C: CellView, R: Rule<C>> App<C, R> {
    pub fn new(
        simulation: Simulation<C, R>,
        delay: Duration,
        steps: u64,
        rule_name: String,
    ) -> Self {
        let state = if simulation.generation_count() >= steps {
            AppState::Finished
        } else {
            AppState::Running
        };
        Self {
            state,
            simulation,
            delay,
            steps,
            grid_view_state: GridViewState::default(),
            message: None,
            rule_name,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Error> {
        execute!(io::stdout(), EnableMouseCapture).map_err(Error::Terminal)?;
        let result = self.main_loop(terminal);
        let disabled = execute!(io::stdout(), DisableMouseCapture).map_err(Error::Terminal);
        result.and(disabled)
    }

    fn main_loop(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Error> {
        let mut last_step = Instant::now();
        while self.state != AppState::Quit {
            terminal
                .draw(|frame| self.render(frame.area(), frame.buffer_mut()))
                .map_err(Error::Terminal)?;

            match self.next_event(last_step) {
                Ok(Some(event)) => self.handle_event(event)?,
                Ok(None) => {}
                Err(e) => return Err(Error::Terminal(e)),
            }

            if self.state == AppState::Running && last_step.elapsed() >= self.delay {
                self.step()?;
                last_step = Instant::now();
            }
        }
        Ok(())
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let [grid_area, info_area] =
            Layout::horizontal([Min(0), Length(INFO_PANEL_WIDTH)]).areas(area);

        GridView::new(self.simulation.grid()).render(grid_area, buf, &mut self.grid_view_state);
        InfoWidget {
            state: &self.state,
            generation: self.simulation.generation_count(),
            steps: self.steps,
            delay: self.delay,
            save_input: match &self.state {
                AppState::SaveMode(save) => Some(&save.file_name),
                _ => None,
            },
            message: self.message.as_deref(),
        }
        .render(info_area, buf);
    }

    fn next_event(&self, last_step: Instant) -> io::Result<Option<Event>> {
        if self.state == AppState::Running {
            let timeout = self.delay.saturating_sub(last_step.elapsed());
            if !event::poll(timeout)? {
                return Ok(None);
            }
        }
        event::read().map(Some)
    }

    fn handle_event(&mut self, event: Event) -> Result<(), Error> {
        match event {
            Event::Key(key) if matches!(self.state, AppState::SaveMode(_)) => {
                self.handle_key_in_save_mode(key)
            }
            Event::Key(key) if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.handle_control_key(key)
            }
            Event::Key(key) => self.handle_key(key),
            Event::Mouse(mouse) => self.handle_mouse(mouse),
            _ => Ok(()),
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> Result<(), Error> {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.exit(),
            KeyCode::Char(' ') | KeyCode::Char('p') => {
                self.toggle_pause();
                Ok(())
            }
            KeyCode::Char('n') if self.state == AppState::Paused => self.step(),
            KeyCode::Char('+') => {
                self.delay = self.delay.saturating_add(DELAY_STEP);
                Ok(())
            }
            KeyCode::Char('-') => {
                self.delay = self.delay.saturating_sub(DELAY_STEP);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) -> Result<(), Error> {
        if mouse.kind == MouseEventKind::Down(MouseButton::Left)
            && let Some(pos) = self.grid_view_state.cell_at(mouse.column, mouse.row)
        {
            self.simulation.cycle_cell_state_at(pos)?;
        }
        Ok(())
    }

    fn toggle_pause(&mut self) {
        match self.state {
            AppState::Running => self.state = AppState::Paused,
            AppState::Paused => self.state = AppState::Running,
            _ => {}
        }
    }

    fn step(&mut self) -> Result<(), Error> {
        self.simulation.step()?;
        if self.simulation.generation_count() >= self.steps {
            self.state = AppState::Finished;
        }
        Ok(())
    }

    fn handle_control_key(&mut self, key: KeyEvent) -> Result<(), Error> {
        match key.code {
            KeyCode::Char('s') => self.handle_save(),
            _ => Ok(()),
        }
    }

    fn handle_save(&mut self) -> Result<(), Error> {
        let prev_state = mem::replace(&mut self.state, AppState::Quit);
        self.state = AppState::SaveMode(SaveMode::new(prev_state));
        self.message = None;
        Ok(())
    }

    fn handle_key_in_save_mode(&mut self, key: KeyEvent) -> Result<(), Error> {
        let AppState::SaveMode(save) = &mut self.state else {
            return Ok(());
        };
        match key.code {
            KeyCode::Enter => self.save(),
            KeyCode::Esc => {
                self.message = None;
                self.exit_save_mode()
            }
            KeyCode::Backspace => {
                save.file_name.pop();
                Ok(())
            }
            KeyCode::Char(c) => {
                save.file_name.push(c);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn save(&mut self) -> Result<(), Error> {
        let AppState::SaveMode(save) = &self.state else {
            return Ok(());
        };
        if save.file_name.trim().is_empty() {
            self.message = Some("Type a file name first".to_string());
            return Ok(());
        }
        let path = rle_path(&save.file_name);
        match save_rle(self.simulation.grid(), &self.rule_name, &path) {
            Ok(()) => {
                self.message = Some(format!("Saved to {}", path.display()));
                self.exit_save_mode()
            }
            Err(error) => {
                self.message = Some(error.to_string());
                Ok(())
            }
        }
    }

    fn exit_save_mode(&mut self) -> Result<(), Error> {
        self.state = match mem::replace(&mut self.state, AppState::Quit) {
            AppState::SaveMode(save) => *save.prev_state,
            other => other,
        };
        Ok(())
    }

    fn exit(&mut self) -> Result<(), Error> {
        self.state = AppState::Quit;
        Ok(())
    }
}

fn rle_path(name: &str) -> PathBuf {
    if name.ends_with(".rle") {
        PathBuf::from(name)
    } else {
        PathBuf::from(format!("{name}.rle"))
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs};

    use super::*;
    use cellular_automata_framework::proj_core::{
        EdgeMode, Grid,
        automata::gol::{GOLCell, GOLRule},
    };

    fn app(steps: u64) -> App<GOLCell, GOLRule> {
        let grid = Grid::new(3, 3, None, EdgeMode::Dead).unwrap();
        let simulation = Simulation::new(grid, GOLRule);
        App::new(
            simulation,
            Duration::from_millis(100),
            steps,
            "gol".to_string(),
        )
    }

    fn send(app: &mut App<GOLCell, GOLRule>, code: KeyCode, modifiers: KeyModifiers) {
        app.handle_event(Event::Key(KeyEvent::new(code, modifiers)))
            .unwrap();
    }

    fn press(app: &mut App<GOLCell, GOLRule>, c: char) {
        send(app, KeyCode::Char(c), KeyModifiers::NONE);
    }

    #[test]
    fn keys_control_the_simulation() {
        let mut app = app(1);

        press(&mut app, ' ');
        assert_eq!(app.state, AppState::Paused);
        press(&mut app, 'n');
        assert_eq!(app.simulation.generation_count(), 1);
        assert_eq!(app.state, AppState::Finished);
        press(&mut app, '+');
        assert_eq!(app.delay, Duration::from_millis(150));
        press(&mut app, 'q');
        assert_eq!(app.state, AppState::Quit);
    }

    #[test]
    fn click_changes_the_cell() {
        let mut app = app(10);
        // the grid panel is 5x5, so its frame leaves exactly 3x3 for the cells
        let area = Rect::new(0, 0, 5 + INFO_PANEL_WIDTH, 5);
        app.render(area, &mut Buffer::empty(area));
        let before = app.simulation.grid().to_string();

        let click = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 1,
            row: 1,
            modifiers: KeyModifiers::NONE,
        };
        app.handle_event(Event::Mouse(click)).unwrap();

        assert_ne!(app.simulation.grid().to_string(), before);
    }

    #[test]
    fn ctrl_s_saves_the_grid() {
        let mut app = app(10);
        let path = env::temp_dir().join(format!(
            "cellular_automata_framework_test_{}.rle",
            std::process::id()
        ));

        send(&mut app, KeyCode::Char('s'), KeyModifiers::CONTROL);
        for c in path.to_str().unwrap().chars() {
            press(&mut app, c);
        }
        send(&mut app, KeyCode::Enter, KeyModifiers::NONE);

        let saved = fs::read_to_string(&path);
        fs::remove_file(&path).unwrap();
        assert!(saved.unwrap().starts_with("x = 3, y = 3, rule = gol"));
        assert_eq!(app.state, AppState::Running);
    }
}

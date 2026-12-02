use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
        MouseButton, MouseEvent, MouseEventKind,
    },
    execute,
};
use projekt_1::proj_core::{Error, rule::Rule, simulation::Simulation};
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

/// How much one key press changes the delay between generations
pub const DELAY_STEP: Duration = Duration::from_millis(50);

/// Width of the side panel, borders included
const INFO_PANEL_WIDTH: u16 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Running,
    Paused,
    Finished,
    Quit,
}

pub struct App<C: CellView, R: Rule<C>> {
    state: AppState,
    simulation: Simulation<C, R>,
    delay: Duration,
    steps: u64,
    grid_view_state: GridViewState,
}

impl<C: CellView, R: Rule<C>> App<C, R> {
    pub fn new(simulation: Simulation<C, R>, delay: Duration, steps: u64) -> Self {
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
        }
    }

    /// Runs the main loop until the user quits, with mouse reporting switched on meanwhile
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Error> {
        execute!(io::stdout(), EnableMouseCapture).map_err(Error::Terminal)?;
        let result = self.main_loop(terminal);
        // also when the loop failed, or the shell would keep receiving mouse codes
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

        // borrows two different fields, so `&mut` to the state is allowed here
        GridView::new(self.simulation.grid()).render(grid_area, buf, &mut self.grid_view_state);
        InfoWidget {
            state: self.state,
            generation: self.simulation.generation_count(),
            steps: self.steps,
            delay: self.delay,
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
            Event::Key(key) if key.kind == KeyEventKind::Press => self.handle_key(key),
            Event::Mouse(mouse) => self.handle_mouse(mouse),
            _ => Ok(()),
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> Result<(), Error> {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.state = AppState::Quit,
            KeyCode::Char(' ') | KeyCode::Char('p') => self.toggle_pause(),
            KeyCode::Char('n') | KeyCode::Right if self.state == AppState::Paused => self.step()?,
            KeyCode::Char('+') => self.delay = self.delay.saturating_add(DELAY_STEP),
            KeyCode::Char('-') => self.delay = self.delay.saturating_sub(DELAY_STEP),
            _ => {}
        }
        Ok(())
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
        self.state = match self.state {
            AppState::Running => AppState::Paused,
            AppState::Paused => AppState::Running,
            other => other,
        };
    }

    fn step(&mut self) -> Result<(), Error> {
        self.simulation.step()?;
        if self.simulation.generation_count() >= self.steps {
            self.state = AppState::Finished;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;
    use projekt_1::proj_core::{
        EdgeMode, Grid, Position,
        automata::gol::{GOLCell, GOLRule},
        cell::Cell,
    };

    fn app(steps: u64) -> App<GOLCell, GOLRule> {
        let grid = Grid::new(3, 3, None, EdgeMode::Dead).unwrap();
        App::new(
            Simulation::new(grid, GOLRule),
            Duration::from_millis(100),
            steps,
        )
    }

    fn press(app: &mut App<GOLCell, GOLRule>, c: char) {
        app.handle_key(KeyEvent::from(KeyCode::Char(c))).unwrap();
    }

    #[test]
    fn space_pauses_and_resumes() {
        let mut app = app(10);

        press(&mut app, ' ');
        assert_eq!(app.state, AppState::Paused);
        press(&mut app, ' ');
        assert_eq!(app.state, AppState::Running);
    }

    #[test]
    fn single_step_only_when_paused() {
        let mut app = app(10);

        press(&mut app, 'n');
        assert_eq!(app.simulation.generation_count(), 0);

        press(&mut app, 'p');
        press(&mut app, 'n');
        assert_eq!(app.simulation.generation_count(), 1);
    }

    #[test]
    fn finishes_after_the_requested_steps() {
        let mut app = app(2);
        press(&mut app, 'p');

        press(&mut app, 'n');
        press(&mut app, 'n');
        assert_eq!(app.state, AppState::Finished);

        press(&mut app, 'n');
        press(&mut app, 'p');
        assert_eq!(app.simulation.generation_count(), 2);
        assert_eq!(app.state, AppState::Finished);
    }

    #[test]
    fn zero_steps_starts_finished() {
        assert_eq!(app(0).state, AppState::Finished);
    }

    #[test]
    fn delay_changes_and_never_goes_below_zero() {
        let mut app = app(10);

        press(&mut app, '+');
        assert_eq!(app.delay, Duration::from_millis(150));
        for _ in 0..5 {
            press(&mut app, '-');
        }
        assert_eq!(app.delay, Duration::ZERO);
    }

    #[test]
    fn q_quits() {
        let mut app = app(10);

        press(&mut app, 'q');
        assert_eq!(app.state, AppState::Quit);
    }

    fn render(app: &mut App<GOLCell, GOLRule>, width: u16, height: u16) -> String {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        app.render(area, &mut buf);
        (0..height)
            .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn screen_shows_both_panels_with_the_app_data() {
        let screen = render(&mut app(40), 60, 15);

        assert!(screen.contains("Grid 3x3"));
        assert!(screen.contains("Generation  0 / 40"));
        assert!(screen.contains("Delay       100 ms"));
        assert!(screen.contains("Running"));
    }

    fn click(app: &mut App<GOLCell, GOLRule>, kind: MouseEventKind, column: u16, row: u16) {
        let mouse = MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        app.handle_mouse(mouse).unwrap();
    }

    /// Where `pos` was drawn on a 60x15 screen during the last render
    fn screen_position_of(app: &App<GOLCell, GOLRule>, pos: Position) -> (u16, u16) {
        (0..60)
            .flat_map(|x| (0..15).map(move |y| (x, y)))
            .find(|&(x, y)| app.grid_view_state.cell_at(x, y) == Some(pos))
            .unwrap()
    }

    fn symbol_at(app: &App<GOLCell, GOLRule>, pos: Position) -> char {
        app.simulation
            .grid()
            .get_cell_at(pos)
            .unwrap()
            .convert_to_char()
    }

    #[test]
    fn left_click_cycles_the_clicked_cell() {
        let mut app = app(10);
        render(&mut app, 60, 15);
        let pos = Position::new(1, 2);
        let before = symbol_at(&app, pos);
        let (x, y) = screen_position_of(&app, pos);

        click(&mut app, MouseEventKind::Down(MouseButton::Left), x, y);

        assert_ne!(symbol_at(&app, pos), before);
        assert_eq!(app.simulation.generation_count(), 0);
    }

    #[test]
    fn other_mouse_events_change_nothing() {
        let mut app = app(10);
        render(&mut app, 60, 15);
        let before = app.simulation.grid().to_string();
        let (x, y) = screen_position_of(&app, Position::new(1, 1));

        click(&mut app, MouseEventKind::Down(MouseButton::Right), x, y);
        click(&mut app, MouseEventKind::Up(MouseButton::Left), x, y);
        click(&mut app, MouseEventKind::Down(MouseButton::Left), 0, 0);

        assert_eq!(app.simulation.grid().to_string(), before);
    }
}

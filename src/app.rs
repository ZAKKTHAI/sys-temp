use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{
    display::dashboard,
    sensors::{self, cpu, hwmon, memory, nvidia},
};

pub fn run() -> anyhow::Result<()> {
    enable_raw_mode()?;

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_loop(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_loop(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> anyhow::Result<()> {
    let mut last_update = Instant::now();
    let mut metrics = sensors::SystemMetrics::default();

    loop {
        if last_update.elapsed() >= Duration::from_secs(1) {
            metrics.temperatures = hwmon::collect();
            metrics.temperatures.extend(nvidia::collect());

            metrics.cpu = cpu::collect();
            metrics.memory = memory::collect();
            metrics.gpus = nvidia::collect_metrics();

            last_update = Instant::now();
        }

        terminal.draw(|frame| {
            dashboard::render(frame, &metrics);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

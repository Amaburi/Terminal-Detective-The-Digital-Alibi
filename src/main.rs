mod state;
mod ui;
mod startup;
mod generator;
mod assistant;

use std::{io, time::Duration};
use tokio::sync::mpsc;
use crossterm::{
    event::{self, Event as CEvent, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tui_input::backend::crossterm::EventHandler;

use crate::state::AppState;

enum Event {
    Tick,
    Key(event::KeyEvent),
}

#[tokio::main]
async fn main() -> Result<(), io::Error> {
    // Setup panic hook to restore terminal
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        original_hook(panic_info);
    }));

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run startup ASCII art sequence (Phase 2 requirement)
    startup::run_startup_sequence(&mut terminal).await?;

    // Setup channels for Event Loop
    let (tx, mut rx) = mpsc::channel(100);

    // Tick task
    let tx_tick = tx.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(50));
        loop {
            interval.tick().await;
            if tx_tick.send(Event::Tick).await.is_err() {
                break;
            }
        }
    });

    // Sub-second timer tick task
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            // We use standard ticks for timer update to avoid complex event enums,
            // but we instead handle decrementing time_remaining inside state using actual 1 second.
            // A simpler way: we'll just track last_tick_time.
        }
    });

    // Keyboard task
    tokio::task::spawn_blocking(move || {
        loop {
            if event::poll(Duration::from_millis(100)).unwrap_or(false) {
                if let Ok(CEvent::Key(key)) = event::read() {
                    let _ = tx.blocking_send(Event::Key(key));
                }
            }
        }
    });

    let mut state = AppState::new();
    let mut last_timer_tick = std::time::Instant::now();

    loop {
        // Handle 1s countdown logic
        if last_timer_tick.elapsed() >= std::time::Duration::from_secs(1) {
            if state.time_remaining_secs > 0 {
                state.time_remaining_secs -= 1;
            }
            last_timer_tick = std::time::Instant::now();
        }

        terminal.draw(|f| ui::draw(f, &state))?;

        if let Some(event) = rx.recv().await {
            match event {
                Event::Tick => {
                    state.tick();
                }
                Event::Key(key) => {
                    match key.code {
                        KeyCode::Esc => {
                            state.should_quit = true;
                        }
                        KeyCode::Enter => {
                            let input_val = state.input.value().to_string();
                            if !input_val.trim().is_empty() {
                                assistant::execute_command(&mut state, &input_val);
                                state.input.reset();
                            }
                        }
                        _ => {
                            state.input.handle_event(&CEvent::Key(key));
                        }
                    }
                }
            }
        }

        if state.should_quit {
            break;
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen
    )?;
    terminal.show_cursor()?;

    Ok(())
}

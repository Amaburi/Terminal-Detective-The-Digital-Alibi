use ratatui::{
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    text::Text,
    widgets::{Block, Paragraph},
};
use std::time::Duration;
use tokio::time;

const LOGO: &str = r#"
  _____                   _             _   
 |_   _|                 (_)           | |  
   | | ___ _ __ _ __ ___  _ _ __   __ _| |  
   | |/ _ \ '__| '_ ` _ \| | '_ \ / _` | |  
   | |  __/ |  | | | | | | | | | | (_| | |  
   \_/\___|_|  |_| |_| |_|_|_| |_|\__,_|_| 
            THE DIGITAL ALIBI
"#;

pub async fn run_startup_sequence<B: Backend>(
    terminal: &mut ratatui::Terminal<B>,
) -> std::io::Result<()>
where
    std::io::Error: From<B::Error>,
{
    // We will render it for 3 seconds
    let end_time = time::Instant::now() + Duration::from_secs(3);

    while time::Instant::now() < end_time {
        terminal.draw(|f| {
            let size = f.area();
            
            // Render logo centered
            let block = Block::default();
            let paragraph = Paragraph::new(Text::raw(LOGO))
                .style(Style::default().fg(Color::LightGreen))
                .alignment(Alignment::Center)
                .block(block);
            
            // To center vertically, we can use an empty layout trick
            let vertical_layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(30),
                    Constraint::Length(10), // Logo height
                    Constraint::Percentage(30),
                ])
                .split(size);

            f.render_widget(paragraph, vertical_layout[1]);
        })?;
        time::sleep(Duration::from_millis(50)).await;
    }

    Ok(())
}

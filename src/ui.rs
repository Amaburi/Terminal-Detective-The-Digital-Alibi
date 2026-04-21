use crate::state::AppState;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style, Modifier},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

// Colors
const COLOR_MAIN_TEXT: Color = Color::Rgb(200, 220, 200);
const COLOR_SARA: Color = Color::Cyan;
const COLOR_WARNING: Color = Color::Rgb(255, 100, 100);

pub fn draw(f: &mut Frame, state: &AppState) {
    // Determine if we should apply flicker shift
    let mut render_area = f.area();
    if state.time_remaining_secs <= 10 && state.is_flickering {
        // Randomly shift area down by 1 for glitch effect (pseudo-random via time)
        if state.time_remaining_secs % 2 == 0 {
            render_area.y = render_area.y.saturating_add(1);
        }
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(1),    // Main area
            Constraint::Length(6), // S.A.R.A Area
            Constraint::Length(3), // Input area
        ])
        .split(render_area);

    draw_header(f, state, chunks[0]);
    draw_main(f, state, chunks[1]);
    draw_sara(f, state, chunks[2]);
    draw_input(f, state, chunks[3]);
}

fn draw_header(f: &mut Frame, state: &AppState, area: Rect) {
    let header_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let title = Paragraph::new(" CASE: THE DIGITAL ALIBI ")
        .style(Style::default().fg(COLOR_MAIN_TEXT).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::BOTTOM));
    
    let timer_color = if state.time_remaining_secs < 30 {
        if state.is_flickering { COLOR_WARNING } else { COLOR_MAIN_TEXT }
    } else {
        COLOR_MAIN_TEXT
    };

    let mins = state.time_remaining_secs / 60;
    let secs = state.time_remaining_secs % 60;
    let time_str = format!(" T-MINUS {:02}:{:02} ", mins, secs);

    let timer = Paragraph::new(time_str)
        .style(Style::default().fg(timer_color).add_modifier(Modifier::BOLD))
        .alignment(ratatui::layout::Alignment::Right)
        .block(Block::default().borders(Borders::BOTTOM));

    f.render_widget(title, header_layout[0]);
    f.render_widget(timer, header_layout[1]);
}

fn colorize_log(log: &str) -> Line<'static> {
    if log.contains("FAILED") || log.contains("DENIED") || log.contains("INTERCEPTED") {
        return Line::from(Span::styled(log.to_string(), Style::default().fg(COLOR_WARNING)));
    }
    if log.contains("SUCCESS") || log.contains("GRANTED") {
        return Line::from(Span::styled(log.to_string(), Style::default().fg(Color::LightGreen)));
    }

    let mut spans = Vec::new();
    let parts: Vec<&str> = log.split(' ').collect();
    
    for (i, p) in parts.iter().enumerate() {
        if p.contains("CRITICAL") || p.contains("BREACH") || p.contains("UNAUTHORIZED") {
            spans.push(Span::styled(p.to_string(), Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)));
        } else if p.starts_with("192.") || p.starts_with("10.") || p.starts_with("172.") {
            spans.push(Span::styled(p.to_string(), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)));
        } else if p.starts_with("RF-") {
            spans.push(Span::styled(p.to_string(), Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
        } else {
             spans.push(Span::styled(p.to_string(), Style::default().fg(COLOR_MAIN_TEXT)));
        }

        if i < parts.len() - 1 {
            spans.push(Span::styled(" ", Style::default().fg(COLOR_MAIN_TEXT)));
        }
    }
    Line::from(spans)
}

fn draw_main(f: &mut Frame, state: &AppState, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" LOG OUTPUT ");

    let inner_area = block.inner(area);
    let mut lines = Vec::new();

    for log in &state.log_history {
        lines.push(colorize_log(log));
    }

    // Append loading bar if active
    if let crate::state::ActiveTask::Processing { name, progress, duration_ticks, .. } = &state.active_task {
        let percent = (*progress as f64 / *duration_ticks as f64) * 100.0;
        let blocks = (*progress as f64 / *duration_ticks as f64) * 20.0;
        
        let filled = "█".repeat(blocks as usize);
        let empty = "░".repeat(20_usize.saturating_sub(blocks as usize));
        
        let bar = format!(" [{}{}] {:.0}% {}", filled, empty, percent, name);
        lines.push(Line::from(Span::styled(bar, Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD))));
    }

    // Calculate scroll offset to always show the bottom of the log
    let total_lines = lines.len() as u16;
    let scroll_offset = if total_lines > inner_area.height {
        total_lines - inner_area.height
    } else {
        0
    };

    let p = Paragraph::new(lines)
        .block(block)
        .scroll((scroll_offset, 0));
    
    f.render_widget(p, area);
}

fn draw_sara(f: &mut Frame, state: &AppState, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" S.A.R.A ");

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let sara_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(12), Constraint::Min(1)])
        .split(inner_area);

    let text = if state.sara_visible_chars <= state.sara_text.len() {
        &state.sara_text[..state.sara_visible_chars]
    } else {
        &state.sara_text
    };

    let face_color = if state.role == crate::state::Role::Hacker {
        COLOR_WARNING
    } else {
        COLOR_SARA
    };

    let face_lines = if state.role == crate::state::Role::Hacker {
        vec![
            "   ___   ",
            "  [>_<]  ",
            "  /___\\  ",
        ]
    } else {
        vec![
            "   ___   ",
            "  [o_o]  ",
            "  /___\\  ",
        ]
    };

    let face_spans: Vec<Line> = face_lines
        .into_iter()
        .map(|l| Line::from(Span::styled(l, Style::default().fg(face_color))))
        .collect();

    let face_paragraph = Paragraph::new(face_spans);

    let text_paragraph = Paragraph::new(Line::from(vec![
        Span::styled("> ", Style::default().fg(face_color)),
        Span::styled(text, Style::default().fg(face_color)),
    ]))
    .wrap(ratatui::widgets::Wrap { trim: true });

    f.render_widget(face_paragraph, sara_layout[0]);
    f.render_widget(text_paragraph, sara_layout[1]);
}

fn draw_input(f: &mut Frame, state: &AppState, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" COMMAND OVERRIDE ");

    let prompt = format!("{} $ ", state.cwd);
    let p = Paragraph::new(format!("{}{}", prompt, state.input.value()))
        .style(Style::default().fg(Color::White))
        .block(block);

    f.render_widget(p, area);
    
    // Make cursor visible dynamically
    f.set_cursor_position((
        area.x + 1 + prompt.len() as u16 + state.input.visual_cursor() as u16,
        area.y + 1,
    ));
}

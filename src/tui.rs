use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Terminal,
};
use std::io;
use std::time::Duration;
use crate::store::SpanStore;

pub fn run(store: SpanStore) -> io::Result<()> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut selected = 0usize;
    let mut list_state = ListState::default();
    list_state.select(Some(0));

    loop {
        // get current data from store
        let mut traces = store.all_traces();
        traces.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

        // clamp selection
        if !traces.is_empty() && selected >= traces.len() {
            selected = traces.len() - 1;
        }
        list_state.select(Some(selected));

        // draw
        terminal.draw(|f| {
            let size = f.size();

            // split screen into header + body + footer
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(0),
                    Constraint::Length(3),
                ])
                .split(size);

            // header
            let header = Paragraph::new(format!(
                " SpanTide  |  traces: {}  |  udp: 0.0.0.0:4317  |  http: 0.0.0.0:8080",
                traces.len()
            ))
            .style(Style::default().fg(Color::Cyan))
            .block(Block::default().borders(Borders::ALL));
            f.render_widget(header, chunks[0]);

            // split body into left (trace list) and right (span detail)
            let body = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
                .split(chunks[1]);

            // left panel — trace list
            let items: Vec<ListItem> = traces
                .iter()
                .map(|(id, spans)| {
                    let total_ms: u64 = spans.iter().map(|s| s.duration_ms).sum();
                    let status = spans.iter().map(|s| s.status).max().unwrap_or(0);
                    let color = if status >= 500 { Color::Red } else { Color::Green };
                    let short_id = if id.len() > 8 { &id[..8] } else { id };
                    ListItem::new(Line::from(vec![
                        Span::styled(
                            format!("{:<10}", short_id),
                            Style::default().fg(Color::Yellow),
                        ),
                        Span::styled(
                            format!("{:>5}ms", total_ms),
                            Style::default().fg(color),
                        ),
                    ]))
                })
                .collect();

            let trace_list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title(" Traces "))
                .highlight_style(
                    Style::default()
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol("▶ ");
            f.render_stateful_widget(trace_list, body[0], &mut list_state);

            // right panel — span waterfall for selected trace
            let detail_text = if traces.is_empty() {
                vec![Line::from(Span::styled(
                    " No traces yet. Send a span over UDP to get started.",
                    Style::default().fg(Color::DarkGray),
                ))]
            } else {
                let (trace_id, spans) = &traces[selected];
                let total_ms: u64 = spans.iter().map(|s| s.duration_ms).sum();

                let mut lines = vec![
                    Line::from(Span::styled(
                        format!(" trace: {}", trace_id),
                        Style::default().fg(Color::Cyan),
                    )),
                    Line::from(Span::styled(
                        format!(" total: {}ms  |  {} spans", total_ms, spans.len()),
                        Style::default().fg(Color::DarkGray),
                    )),
                    Line::from(""),
                ];

                for span in spans {
                    let bar_width = 30usize;
                    let filled = if total_ms > 0 {
                        ((span.duration_ms as f64 / total_ms as f64) * bar_width as f64) as usize
                    } else {
                        0
                    };
                    let bar = format!(
                        "[{}{}]",
                        "█".repeat(filled),
                        "░".repeat(bar_width - filled)
                    );

                    let color = if span.status >= 500 {
                        Color::Red
                    } else {
                        Color::Green
                    };

                    lines.push(Line::from(vec![
                        Span::styled(
                            format!(" {:<20}", span.operation),
                            Style::default().fg(Color::White),
                        ),
                        Span::styled(bar, Style::default().fg(color)),
                        Span::styled(
                            format!(" {}ms", span.duration_ms),
                            Style::default().fg(Color::Yellow),
                        ),
                    ]));

                    lines.push(Line::from(Span::styled(
                        format!("   {}", span.service),
                        Style::default().fg(Color::DarkGray),
                    )));
                }

                lines
            };

            let detail = Paragraph::new(detail_text)
                .block(Block::default().borders(Borders::ALL).title(" Span Detail "));
            f.render_widget(detail, body[1]);

            // footer
            let footer = Paragraph::new(
                " [q] quit   [↑↓] navigate traces   [r] refresh",
            )
            .style(Style::default().fg(Color::DarkGray))
            .block(Block::default().borders(Borders::ALL));
            f.render_widget(footer, chunks[2]);
        })?;

        // handle input (non-blocking, 250ms timeout)
        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Down => {
                        let traces = store.all_traces();
                        if selected + 1 < traces.len() {
                            selected += 1;
                        }
                    }
                    KeyCode::Up => {
                        if selected > 0 {
                            selected -= 1;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
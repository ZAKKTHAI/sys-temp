use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

pub fn render(frame: &mut Frame, area: Rect, title: &str, percent: Option<f64>, value_text: &str) {
    let Some(percent) = percent else {
        return;
    };

    let ratio = (percent / 100.0).clamp(0.0, 1.0);
    let segment_count = area.width.saturating_sub(2) as usize;

    if segment_count == 0 || area.height == 0 {
        return;
    }

    let active = (ratio * segment_count as f64).round() as usize;

    let mut spans = vec![
        Span::styled(format!("{:<16} ", title), Style::default().fg(Color::White)),
        Span::styled(
            format!("{:>20} ", value_text),
            Style::default().fg(Color::Cyan),
        ),
    ];

    let available = segment_count.saturating_sub(16 + 10 + 2);

    let active = (ratio * available as f64).round() as usize;

    for i in 0..available {
        let color = if i < active {
            if ratio >= 0.9 {
                Color::Red
            } else if ratio >= 0.7 {
                Color::Yellow
            } else {
                Color::Cyan
            }
        } else {
            Color::DarkGray
        };

        let symbol = if i < active { "█" } else { "░" };

        spans.push(Span::styled(symbol, Style::default().fg(color)));
    }

    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

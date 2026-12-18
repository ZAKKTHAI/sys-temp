use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    widgets::{
        Paragraph,
        canvas::{Canvas, Circle, Line},
    },
};

use crate::display::red_zone::RedZone;

pub struct GaugeConfig<'a> {
    pub title: &'a str,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub divisions: usize,
    pub red_zone: Option<RedZone>,
}

pub fn render(frame: &mut Frame, area: Rect, config: &GaugeConfig) {
    if area.width < 15 || area.height < 9 || config.divisions == 0 {
        return;
    }

    let range = config.max - config.min;
    if range <= 0.0 {
        return;
    }

    let value = config.value.clamp(config.min, config.max);
    let ratio = (value - config.min) / range;
    let needle_angle = (270.0 - ratio * 270.0).to_radians();

    let needle_length = 29.0;

    let needle_x = needle_length * needle_angle.cos();
    let needle_y = needle_length * needle_angle.sin();

    let canvas = Canvas::default()
        .marker(ratatui::symbols::Marker::Braille)
        .x_bounds([-50.0, 50.0])
        .y_bounds([-50.0, 50.0])
        .paint(|ctx| {
            // Outer bezel
            ctx.draw(&Circle {
                x: 0.0,
                y: 0.0,
                radius: 43.0,
                color: Color::Gray,
            });

            // Inner bezel
            ctx.draw(&Circle {
                x: 0.0,
                y: 0.0,
                radius: 40.0,
                color: Color::DarkGray,
            });

            // Scale ticks
            for i in 0..=config.divisions * 5 {
                let ratio = i as f64 / (config.divisions * 5) as f64;
                let angle = (270.0 - ratio * 270.0).to_radians();

                let tick_value = config.min + range * ratio;

                let major = i % 5 == 0;
                let inner = if major { 32.0 } else { 36.0 };

                let color = if config
                    .red_zone
                    .is_some_and(|zone| zone.contains(tick_value))
                {
                    Color::Red
                } else if major {
                    Color::White
                } else {
                    Color::DarkGray
                };

                ctx.draw(&Line {
                    x1: inner * angle.cos(),
                    y1: inner * angle.sin(),
                    x2: 40.0 * angle.cos(),
                    y2: 40.0 * angle.sin(),
                    color,
                });
            }

            // Needle
            ctx.draw(&Line {
                x1: 0.0,
                y1: 0.0,
                x2: needle_x,
                y2: needle_y,
                color: Color::Red,
            });

            // Needle pivot
            ctx.draw(&Circle {
                x: 0.0,
                y: 0.0,
                radius: 2.0,
                color: Color::Red,
            });
        });

    frame.render_widget(canvas, area);

    let center_x = area.x + area.width / 2;
    let center_y = area.y + area.height / 2;

    // Numeric scale labels
    for i in 0..=config.divisions {
        let ratio = i as f64 / config.divisions as f64;
        let angle = (270.0 - ratio * 270.0).to_radians();

        let label_radius = 35.0;

        let x = center_x as f64 + label_radius * angle.cos() * area.width as f64 / 100.0;
        let y = center_y as f64 - label_radius * angle.sin() * area.height as f64 / 100.0;

        let label_value = config.min + range * ratio;
        let label = format!("{:.0}", label_value);

        let width = label.len() as u16 + 1;
        let x = (x as u16).saturating_sub(width / 2);
        let y = y.round() as u16;

        frame.render_widget(
            Paragraph::new(label)
                .style(Style::default().fg(Color::White))
                .alignment(Alignment::Center),
            Rect {
                x,
                y,
                width,
                height: 1,
            },
        );
    }

    let info_y = (center_y + 1).min(area.bottom().saturating_sub(2));

    let value_color = if config
        .red_zone
        .is_some_and(|zone| zone.contains(config.value))
    {
        Color::Red
    } else {
        Color::White
    };

    frame.render_widget(
        Paragraph::new(format!("{}\nTEMP {:.0}°C", config.title, config.value))
            .style(
                Style::default()
                    .fg(value_color)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Right),
        Rect {
            x: area.x,
            y: info_y,
            width: area.width,
            height: 2,
        },
    );
}

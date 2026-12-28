//! Colors and small drawing helpers shared by the panels.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Padding, Widget},
};

pub type Rgb = (u8, u8, u8);

pub const GREEN: Rgb = (126, 211, 135);
pub const YELLOW: Rgb = (240, 200, 110);
pub const RED: Rgb = (240, 105, 120);

pub const BLUE: Rgb = (110, 170, 250);
pub const PURPLE: Rgb = (185, 150, 250);
pub const TEAL: Rgb = (95, 210, 205);
pub const ORANGE: Rgb = (245, 165, 110);
pub const PINK: Rgb = (240, 145, 200);

pub const BASE: Rgb = (22, 24, 34);
const MUTED_RGB: Rgb = (125, 132, 155);
const TRACK_RGB: Rgb = (58, 62, 80);

pub const MUTED: Color = color(MUTED_RGB);
const TRACK: Color = color(TRACK_RGB);

pub const fn color((r, g, b): Rgb) -> Color {
    Color::Rgb(r, g, b)
}

fn mix(from: Rgb, to: Rgb, amount: f64) -> Rgb {
    let channel = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * amount).round() as u8;
    (
        channel(from.0, to.0),
        channel(from.1, to.1),
        channel(from.2, to.2),
    )
}

/// Fades from green through yellow to red as `percent` goes from 0 to 100.
pub fn load_color(percent: f64) -> Color {
    let position = percent.clamp(0.0, 100.0) / 50.0;
    color(if position < 1.0 {
        mix(GREEN, YELLOW, position)
    } else {
        mix(YELLOW, RED, position - 1.0)
    })
}

pub fn panel(title: &str, accent: Rgb) -> Block<'_> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(color(mix(BASE, accent, 0.45))))
        .padding(Padding::horizontal(1))
        .title(Line::from(format!(" {title} ").fg(color(accent)).bold()))
}

pub fn missing() -> Span<'static> {
    "N/A".fg(MUTED)
}

/// A bar whose cells are colored by their position, so it reddens as it fills.
pub fn meter(percent: f64, width: usize) -> Vec<Span<'static>> {
    let filled = (percent.clamp(0.0, 100.0) / 100.0 * width as f64).round() as usize;
    let mut spans: Vec<_> = (0..filled)
        .map(|cell| "━".fg(load_color((cell + 1) as f64 * 100.0 / width as f64)))
        .collect();
    spans.push("━".repeat(width - filled).fg(TRACK));
    spans
}

/// A labelled meter that fills `width`: 6 columns of label and 5 of percentage.
pub fn meter_line(label: &str, percent: f64, width: u16) -> Line<'static> {
    let mut spans = vec![format!("{label:<6}").fg(MUTED)];
    spans.extend(meter(percent, width.saturating_sub(11) as usize));
    spans.push(format!(" {percent:>3.0}%").fg(load_color(percent)).bold());
    Line::from(spans)
}

#[derive(Clone, Copy)]
pub enum GraphColor {
    /// Green at the bottom, red at the top.
    Load,
    /// Shades of one color, brightest at the top.
    Accent(Rgb),
}

/// A filled braille graph with two samples per column, newest on the right.
pub struct Graph<I> {
    /// Samples, newest first.
    pub samples: I,
    pub max: f64,
    pub color: GraphColor,
}

impl<I: Iterator<Item = f64>> Widget for Graph<I> {
    fn render(mut self, area: Rect, buf: &mut Buffer) {
        // Braille dots of each half of a cell, from the bottom up.
        const LEFT: [u32; 4] = [0x40, 0x04, 0x02, 0x01];
        const RIGHT: [u32; 4] = [0x80, 0x20, 0x10, 0x08];

        let dots = area.height as usize * 4;
        for x in (area.left()..area.right()).rev() {
            // Every sample draws at least one dot, which gives the graph a baseline.
            let mut level = || {
                self.samples.next().map_or(0, |sample| {
                    ((sample / self.max * dots as f64).round() as usize).clamp(1, dots)
                })
            };
            let right = level();
            let left = level();

            for row in 0..area.height {
                let below = row as usize * 4;
                let bits = |level: usize, dots: [u32; 4]| -> u32 {
                    dots.iter().take(level.saturating_sub(below)).sum()
                };
                let pattern = bits(left, LEFT) + bits(right, RIGHT);
                if pattern == 0 {
                    break;
                }

                let height = (row as f64 + 0.5) / area.height as f64;
                let fg = match self.color {
                    GraphColor::Load => load_color(height * 100.0),
                    GraphColor::Accent(accent) => color(mix(BASE, accent, 0.5 + height / 2.0)),
                };
                buf[(x, area.bottom() - 1 - row)]
                    .set_char(char::from_u32(0x2800 + pattern).unwrap_or(' '))
                    .set_fg(fg);
            }
        }
    }
}

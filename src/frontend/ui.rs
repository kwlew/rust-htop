use std::{
    collections::VecDeque,
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Cell, Paragraph, Row, Table},
};
use sysinfo::InterfaceOperationalState;

use super::widgets::{
    BASE, BLUE, GREEN, Graph, GraphColor, MUTED, ORANGE, PINK, PURPLE, RED, Rgb, TEAL, YELLOW,
    color, load_color, meter, meter_line, missing, panel,
};
use crate::{
    system::{SystemMonitor, disk::DiskInfo, network::InterfaceInfo},
    utils::units::{format_rate, to_farenheit, to_gigabits},
};

const REFRESH: Duration = Duration::from_secs(1);
/// CPU usage needs two samples, so the first refresh comes early.
const FIRST_REFRESH: Duration = Duration::from_millis(250);
const HISTORY: usize = 1024;

/// Below this width the Memory, GPU and Fans panels stack vertically.
const WIDE: u16 = 80;
const THREAD_CELL: u16 = 19;
const CPU_HEIGHT: u16 = 6;
/// CPU height to preserve before giving the network panel its full size.
const CPU_COMFORTABLE: u16 = 9;
/// Panel width from which the network graphs appear next to the table.
const NETWORK_GRAPHS: u16 = 96;
const MAX_INTERFACES: usize = 4;
/// Keeps the graph flat when there is only background traffic.
const MIN_NETWORK_SCALE: f64 = 100.0 * 1024.0;

pub struct UI {
    monitor: SystemMonitor,
    /// CPU usage samples, newest first.
    cpu_history: VecDeque<f64>,
    /// Bytes received and transmitted per second, newest first.
    network_history: VecDeque<(f64, f64)>,
    last_update: Instant,
    /// Time covered by the current disk and network counters.
    sample_time: Duration,
    paused: bool,
    fahrenheit: bool,
    quit: bool,
}

impl UI {
    pub fn new(monitor: SystemMonitor) -> Self {
        Self {
            monitor,
            cpu_history: VecDeque::with_capacity(HISTORY),
            network_history: VecDeque::with_capacity(HISTORY),
            last_update: Instant::now(),
            sample_time: REFRESH,
            paused: false,
            fahrenheit: false,
            quit: false,
        }
    }

    /// Takes over the terminal until the user quits, then restores it.
    pub fn run(mut self) -> io::Result<()> {
        ratatui::run(|terminal| self.event_loop(terminal))
    }

    fn event_loop(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.quit {
            terminal.draw(|frame| self.draw(frame))?;

            let interval = if self.cpu_history.is_empty() {
                FIRST_REFRESH
            } else {
                REFRESH
            };
            let timeout = if self.paused {
                REFRESH
            } else {
                interval.saturating_sub(self.last_update.elapsed())
            };

            if event::poll(timeout)?
                && let Event::Key(key) = event::read()?
                && key.is_press()
            {
                self.handle_key(key);
            }

            if !self.paused && self.last_update.elapsed() >= interval {
                self.refresh();
            }
        }

        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.quit = true;
            }
            KeyCode::Char(' ') => self.paused = !self.paused,
            KeyCode::Char('f') => self.fahrenheit = !self.fahrenheit,
            _ => {}
        }
    }

    fn refresh(&mut self) {
        self.monitor.update();
        self.sample_time = self.last_update.elapsed();
        self.last_update = Instant::now();

        self.cpu_history.truncate(HISTORY - 1);
        self.cpu_history
            .push_front(self.monitor.cpu.usage.unwrap_or(0.0).into());

        let (received, transmitted) = self.monitor.network.traffic();
        self.network_history.truncate(HISTORY - 1);
        self.network_history
            .push_front((self.per_second(received), self.per_second(transmitted)));
    }

    fn draw(&self, frame: &mut Frame) {
        let wide = frame.area().width >= WIDE;
        let disks = self.monitor.storage.disks.len() as u16;
        let fans = self.fan_count();

        // Panel heights include two border rows.
        let mut panels = vec![(Panel::Memory, 6)];
        if self.monitor.gpu.is_some() {
            panels.push((Panel::Gpu, 5));
        }
        if fans > 0 {
            panels.push((Panel::Fans, fans + 2));
        }
        let panels_height = if wide {
            panels.iter().map(|&(_, height)| height).max().unwrap_or(0)
        } else {
            panels.iter().map(|&(_, height)| height).sum()
        };

        // On short terminals the network panel shrinks to a single line.
        let area = frame.area();
        let interfaces = self.monitor.network.interfaces.len().min(MAX_INTERFACES) as u16;
        let full_network = (interfaces + 3).max(6);
        let network_height =
            if 1 + CPU_COMFORTABLE + panels_height + full_network + disks + 3 <= area.height {
                full_network
            } else {
                3
            };

        let [header, cpu, middle, network, storage] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(CPU_HEIGHT),
            Constraint::Length(panels_height),
            Constraint::Length(network_height),
            Constraint::Length(disks + 3),
        ])
        .areas(area);

        self.draw_header(frame, header);
        self.draw_cpu(frame, cpu);

        let areas = if wide {
            Layout::horizontal(panels.iter().map(|_| Constraint::Fill(1))).split(middle)
        } else {
            Layout::vertical(panels.iter().map(|&(_, height)| Constraint::Length(height)))
                .split(middle)
        };
        for (&(panel, _), &area) in panels.iter().zip(areas.iter()) {
            match panel {
                Panel::Memory => self.draw_memory(frame, area),
                Panel::Gpu => self.draw_gpu(frame, area),
                Panel::Fans => self.draw_fans(frame, area),
            }
        }

        self.draw_network(frame, network);
        self.draw_disks(frame, storage);
    }

    fn draw_header(&self, frame: &mut Frame, area: Rect) {
        let badge = |text: &'static str, bg| text.fg(color(BASE)).bg(color(bg)).bold();
        let mut title = vec![badge(" rust-htop ", BLUE)];
        if self.paused {
            title.push(" ".into());
            title.push(badge(" PAUSED ", YELLOW));
        }

        let unit = if self.fahrenheit { "°C" } else { "°F" };
        let pause = if self.paused { "resume" } else { "pause" };
        let key = |name: &'static str| name.fg(color(BLUE)).bold();
        let keys = Line::from(vec![
            key("space"),
            format!(" {pause}  ").fg(MUTED),
            key("f"),
            format!(" {unit}  ").fg(MUTED),
            key("q"),
            " quit ".fg(MUTED),
        ]);

        let [left, right] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(keys.width() as u16)])
                .areas(area);
        frame.render_widget(Line::from(title), left);
        frame.render_widget(keys, right);
    }

    fn draw_cpu(&self, frame: &mut Frame, area: Rect) {
        let cpu = &self.monitor.cpu;

        let mut summary = Vec::new();
        if let Some(usage) = cpu.usage {
            summary.push(format!(" {usage:.0}% ").fg(load_color(usage.into())).bold());
        }
        if let Some(temp) = cpu.temperature {
            summary.push(self.temperature(temp.into()));
            summary.push(" ".into());
        }
        let count = match cpu.cores {
            Some(cores) => format!(" {cores} cores, {} threads ", cpu.threads),
            None => format!(" {} threads ", cpu.threads),
        };

        let block = panel("CPU", BLUE)
            .title(Line::from(summary))
            .title(Line::from(count.fg(MUTED)).right_aligned());
        let mut inner = block.inner(area);
        frame.render_widget(block, area);

        if !cpu.core_temperatures.is_empty() && inner.height > 3 {
            let [rest, temps] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
            inner = rest;

            let mut line = vec!["Cores ".fg(MUTED)];
            for &(id, temp) in &cpu.core_temperatures {
                line.push(format!(" {id}:").fg(MUTED));
                // Only the degree sign, so the row still fits in 80 columns.
                let mut temp = self.temperature(temp.into());
                temp.content = temp.content.trim_end_matches(['C', 'F']).to_owned().into();
                line.push(temp);
            }
            frame.render_widget(Line::from(line), temps);
        }

        if inner.is_empty() {
            return;
        }

        // Threads fill columns top to bottom; the history graph gets the rest.
        let columns = cpu.thread_usage.len().div_ceil(inner.height as usize) as u16;
        let grid_width = (columns * THREAD_CELL).min(inner.width);
        let [history, grid] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(grid_width)])
                .spacing(if grid_width < inner.width { 1 } else { 0 })
                .areas(inner);

        frame.render_widget(
            Graph {
                samples: self.cpu_history.iter().copied(),
                max: 100.0,
                color: GraphColor::Load,
            },
            history,
        );

        for (index, &usage) in cpu.thread_usage.iter().enumerate() {
            let column = index as u16 / grid.height;
            let cell = Rect {
                x: grid.x + column * THREAD_CELL,
                y: grid.y + index as u16 % grid.height,
                width: THREAD_CELL - 1,
                height: 1,
            }
            .intersection(grid);

            let mut line = vec![format!("{index:>3} ").fg(MUTED)];
            line.extend(meter(usage.into(), 9));
            line.push(format!(" {usage:>3.0}%").fg(load_color(usage.into())));
            frame.render_widget(Line::from(line), cell);
        }
    }

    fn draw_memory(&self, frame: &mut Frame, area: Rect) {
        let memory = &self.monitor.memory;
        let block = panel("Memory", PURPLE);
        let width = block.inner(area).width;

        let mut lines = Vec::new();
        for (label, used, total) in [
            ("RAM", memory.used_memory(), memory.total_memory),
            ("Swap", memory.used_swap(), memory.total_swap_memory),
        ] {
            if total == 0 {
                lines.push(Line::from(vec![
                    format!("{label:<6}").fg(MUTED),
                    "none".fg(MUTED),
                ]));
                continue;
            }
            lines.push(meter_line(label, used as f64 * 100.0 / total as f64, width));
            lines.push(Line::from(format!(
                "      {:.1} / {:.1} GiB",
                to_gigabits(used),
                to_gigabits(total)
            )));
        }

        frame.render_widget(Paragraph::new(lines).block(block), area);
    }

    fn draw_gpu(&self, frame: &mut Frame, area: Rect) {
        let Some(gpu) = &self.monitor.gpu else {
            return;
        };
        let block = panel("GPU", GREEN).title(Line::from(format!(" {} ", gpu.name()).fg(MUTED)));
        let width = block.inner(area).width;

        let load = match gpu.usage() {
            Some(usage) => meter_line("Load", usage.into(), width),
            None => Line::from(vec!["Load  ".fg(MUTED), missing()]),
        };
        let temp = gpu
            .temperature()
            .map_or_else(missing, |temp| self.temperature(temp.into()));
        let power = gpu
            .power_usage()
            .map_or_else(missing, |watts| format!("{watts:.1} W").into());

        let lines = vec![
            load,
            Line::from(vec!["Temp  ".fg(MUTED), temp]),
            Line::from(vec!["Power ".fg(MUTED), power]),
        ];
        frame.render_widget(Paragraph::new(lines).block(block), area);
    }

    fn draw_fans(&self, frame: &mut Frame, area: Rect) {
        let Some(info) = &self.monitor.fan else {
            return;
        };

        let rows = info.fans().iter().map(|fan| {
            let rpm = match fan.rpm {
                Some(rpm) => Line::from(format!("{rpm} RPM")),
                None => Line::from(missing()),
            };
            Row::new([
                Cell::from(fan.label.as_str().fg(MUTED)),
                Cell::from(rpm.right_aligned()),
            ])
        });
        let table = Table::new(rows, [Constraint::Fill(1), Constraint::Length(9)])
            .block(panel("Fans", TEAL));
        frame.render_widget(table, area);
    }

    fn draw_disks(&self, frame: &mut Frame, area: Rect) {
        let block = panel("Disks", ORANGE);
        let width = block.inner(area).width;

        // Columns in display order, with the panel width each one needs to appear.
        let columns = [
            ("Mount", Constraint::Fill(2), 0),
            ("Device", Constraint::Fill(3), 100),
            ("Type", Constraint::Length(11), 88),
            ("Used", Constraint::Length(10), 0),
            ("", Constraint::Length(5), 0),
            ("Size", Constraint::Length(11), 50),
            ("Temp", Constraint::Length(6), 0),
            ("Read", Constraint::Length(12), 70),
            ("Write", Constraint::Length(12), 70),
        ];
        let visible = |index: usize| width >= columns[index].2;

        let rows = self.monitor.storage.disks.iter().map(|disk| {
            let cells = self.disk_cells(disk);
            Row::new(
                cells
                    .into_iter()
                    .enumerate()
                    .filter(|&(index, _)| visible(index))
                    .map(|(_, cell)| cell),
            )
        });
        let shown = columns
            .iter()
            .enumerate()
            .filter(|&(index, _)| visible(index));
        let header = Row::new(shown.clone().map(|(index, &(name, ..))| {
            let line = Line::from(name);
            if index >= 5 {
                line.right_aligned()
            } else {
                line
            }
        }))
        .style(Style::new().fg(MUTED));

        let table = Table::new(rows, shown.map(|(_, &(_, constraint, _))| constraint))
            .header(header)
            .block(block);
        frame.render_widget(table, area);
    }

    fn disk_cells(&self, disk: &DiskInfo) -> [Line<'static>; 9] {
        let (bar, percent) = match disk.usage_percentage() {
            Some(usage) => (
                Line::from(meter(usage, 10)),
                Line::from(format!("{usage:>3.0}%")),
            ),
            None => (Line::default(), Line::from(missing())),
        };
        let temp = disk
            .temperature
            .map_or_else(missing, |temp| self.temperature(temp.into()));
        let rate = |bytes: Option<u64>| {
            let span =
                bytes.map_or_else(missing, |bytes| format_rate(self.per_second(bytes)).into());
            Line::from(span).right_aligned()
        };

        [
            Line::from(disk.mount_point.display().to_string()),
            Line::from(disk.name.display().to_string().fg(MUTED)),
            Line::from(format!("{} {}", disk.kind, disk.filesystem.display()).fg(MUTED)),
            bar,
            percent,
            Line::from(format!("{:.1} GiB", to_gigabits(disk.total_space))).right_aligned(),
            Line::from(temp).right_aligned(),
            rate(disk.io.map(|io| io.read_bytes)),
            rate(disk.io.map(|io| io.written_bytes)),
        ]
    }

    fn draw_network(&self, frame: &mut Frame, area: Rect) {
        let interfaces = &self.monitor.network.interfaces;
        let (down, up) = self.network_history.front().copied().unwrap_or_default();
        let rates = Line::from(vec![
            format!("↓ {}", format_rate(down)).fg(color(TEAL)).bold(),
            "  ".into(),
            format!("↑ {}", format_rate(up)).fg(color(PINK)).bold(),
        ]);

        let mut block = panel("Network", PINK);
        let inner = block.inner(area);
        if inner.height < 2 {
            frame.render_widget(Paragraph::new(rates).block(block), area);
            return;
        }

        let graphs = inner.width >= NETWORK_GRAPHS;
        if !graphs {
            let mut title = rates;
            title.spans.insert(0, " ".into());
            title.spans.push(" ".into());
            block = block.title(title.right_aligned());
        }
        let shown = interfaces.len().min(inner.height as usize - 1);
        if shown < interfaces.len() {
            let hidden = format!(" +{} more ", interfaces.len() - shown);
            block = block.title_bottom(Line::from(hidden.fg(MUTED)));
        }
        frame.render_widget(block, area);

        let table_area = if graphs {
            let [table, download, upload] = Layout::horizontal([
                Constraint::Fill(2),
                Constraint::Fill(1),
                Constraint::Fill(1),
            ])
            .spacing(3)
            .areas(inner);
            let received = self.network_history.iter().map(|&(down, _)| down);
            let transmitted = self.network_history.iter().map(|&(_, up)| up);
            draw_traffic(frame, download, "↓", TEAL, received);
            draw_traffic(frame, upload, "↑", PINK, transmitted);
            table
        } else {
            inner
        };

        let header = Row::new([
            Line::from("Interface"),
            Line::from("Address"),
            Line::from("Down").right_aligned(),
            Line::from("Up").right_aligned(),
        ])
        .style(Style::new().fg(MUTED));
        let rows = interfaces[..shown]
            .iter()
            .map(|interface| Row::new(self.interface_cells(interface)));
        let table = Table::new(
            rows,
            [
                Constraint::Length(17),
                Constraint::Fill(1),
                Constraint::Length(11),
                Constraint::Length(11),
            ],
        )
        .header(header);
        frame.render_widget(table, table_area);
    }

    fn interface_cells(&self, interface: &InterfaceInfo) -> [Line<'static>; 4] {
        let online = match interface.state {
            InterfaceOperationalState::Up => true,
            InterfaceOperationalState::Unknown => !interface.addresses.is_empty(),
            _ => false,
        };
        let dot = if online {
            "● ".fg(color(GREEN))
        } else {
            "○ ".fg(MUTED)
        };

        // IPv4 is shorter and usually the one people look for.
        let address = interface
            .addresses
            .iter()
            .find(|network| network.addr.is_ipv4())
            .or(interface.addresses.first())
            .map_or_else(|| "-".fg(MUTED), |network| network.addr.to_string().into());

        let rate = |bytes: u64, accent| {
            let text = format_rate(self.per_second(bytes));
            let style = if bytes == 0 { MUTED } else { color(accent) };
            Line::from(text.fg(style)).right_aligned()
        };

        [
            Line::from(vec![dot, interface.name.display().to_string().into()]),
            Line::from(address),
            rate(interface.received, TEAL),
            rate(interface.transmitted, PINK),
        ]
    }

    fn per_second(&self, bytes: u64) -> f64 {
        bytes as f64 / self.sample_time.as_secs_f64()
    }

    fn fan_count(&self) -> u16 {
        self.monitor
            .fan
            .as_ref()
            .map_or(0, |info| info.fans().len() as u16)
    }

    /// Formats a temperature in the selected unit, colored by how hot it is.
    fn temperature(&self, celsius: f64) -> Span<'static> {
        let level = match celsius {
            t if t >= 85.0 => RED,
            t if t >= 70.0 => YELLOW,
            _ => GREEN,
        };
        let text = if self.fahrenheit {
            format!("{:.0}°F", to_farenheit(celsius))
        } else {
            format!("{celsius:.0}°C")
        };
        text.fg(color(level))
    }
}

/// Draws the current rate and the peak on screen above a graph scaled to that peak.
fn draw_traffic(
    frame: &mut Frame,
    area: Rect,
    arrow: &str,
    accent: Rgb,
    samples: impl Iterator<Item = f64> + Clone,
) {
    let [label, graph] = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
    let current = samples.clone().next().unwrap_or(0.0);
    let peak = samples
        .clone()
        .take(graph.width as usize * 2)
        .fold(0.0, f64::max);

    let rate = format!("{arrow} {}", format_rate(current));
    frame.render_widget(Line::from(rate.fg(color(accent)).bold()), label);
    let peak_label = format!("peak {}", format_rate(peak));
    frame.render_widget(Line::from(peak_label.fg(MUTED)).right_aligned(), label);
    frame.render_widget(
        Graph {
            samples,
            max: peak.max(MIN_NETWORK_SCALE),
            color: GraphColor::Accent(accent),
        },
        graph,
    );
}

#[derive(Clone, Copy)]
enum Panel {
    Memory,
    Gpu,
    Fans,
}

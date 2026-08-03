use ratatui::buffer::Buffer;
use ratatui::symbols;
use ratatui::layout::{Rect, Direction};
use ratatui::style::{Style, Stylize};
use ratatui::widgets::{LineGauge, Widget};
use ratatui::text::{Line, Span};
use ratatui::layout::{Layout, Constraint};

use crate::data::memory::MemoryInfo;

macro_rules! memory_info {
    ($key:expr, $value:expr) => {
        Line::from_iter([
            Span::from($key).bold(),
            Span::from(format!(": {:.1}GB", $value)),
        ])
    };
}

pub struct MemoryStatus<'a> {
    pub mem: &'a MemoryInfo,
}

impl<'a> Widget for MemoryStatus<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![
                Constraint::Ratio(1, 3),
                Constraint::Ratio(1, 3),
                Constraint::Ratio(1, 3),
            ])
            .split(area);

        memory_info!("Total", self.mem.total()).render(layout[0], buf);
        memory_info!("Available", self.mem.available()).render(layout[1], buf);
        memory_info!("Free", self.mem.free()).render(layout[2], buf);
    }
}

pub fn memory_gauge(ratio: &f64) -> LineGauge<'_> {
    LineGauge::default()
        .filled_style(Style::new().white().on_green().bold())
        .unfilled_style(Style::new().gray().on_black())
        .label("Memory")
        .ratio(*ratio)
        .filled_symbol(symbols::line::THICK_HORIZONTAL)
        .unfilled_symbol(symbols::line::THICK_HORIZONTAL)
}
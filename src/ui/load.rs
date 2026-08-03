use ratatui::{DefaultTerminal, Frame, layout::Layout, layout::Constraint};
use ratatui::text::{Line, Span};
use ratatui::style::Stylize;

use crate::Result;
use crate::ui::api::get_memory_usage;
use crate::ui::gauge::{self, MemoryStatus};

pub fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::poll(std::time::Duration::from_millis(250))? {
            if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                if key.code == crossterm::event::KeyCode::Char('q') {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn render(frame: &mut Frame) {
    let constraints = [
        Constraint::Length(1),
        Constraint::Max(2),
        Constraint::Fill(1),
    ];
    let layout = Layout::vertical(constraints).spacing(1);
    let [top, first, second] = frame.area().layout(&layout);
    
    let title = Line::from_iter([
        Span::from("Gauge Widget").bold(),
        Span::from(" (Press 'q' to quit)"),
    ]);
    let mem = get_memory_usage().expect("get memory usage (ui)");
    frame.render_widget(title.centered(), top);
    frame.render_widget(MemoryStatus { mem: &mem }, first);
    frame.render_widget(gauge::memory_gauge(&mem.ratio()), second);
}
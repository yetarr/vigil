use vigil::Result;
use vigil::ui::load;

fn main() -> Result<()> {
    let mut terminal = ratatui::init();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        ratatui::restore();
        default_hook(info);
    }));
    load::run(&mut terminal)?;
    ratatui::restore();
    Ok(())
}

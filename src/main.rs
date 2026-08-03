use vigil::Result;
use vigil::ui::load;

fn main() -> Result<()> {
    let mut terminal = ratatui::init();
    load::run(&mut terminal)?;
    ratatui::restore();
    Ok(())
}

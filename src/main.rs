mod terminalowe_ui;
mod matematyka;

use crate::terminalowe_ui::tui::App;
// use crate::matematyka::*;
use color_eyre::Result;
// use ratatui::style::Stylize;



fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let app_result = App::new().run(terminal);
    ratatui::restore();
    app_result
}

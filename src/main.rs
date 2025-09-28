mod app;
mod browser;
mod ui;
mod js;
mod tab_manager;
mod command_palette;

use app::App;
fn main () {
   let app = App::new();
    app.run(); 
}

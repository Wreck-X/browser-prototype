use gtk::{Application, ApplicationWindow, Widget};
use gtk::prelude::*;

pub fn build_window(app: &Application, title: &str, content: impl IsA<Widget>) -> ApplicationWindow {
    ApplicationWindow::builder()
        .application(app)
        .title(title)
        .default_width(1024)
        .default_height(768)
        .child(&content)
        .build()
}

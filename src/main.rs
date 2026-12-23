use adw::prelude::*;
use gtk::glib;

use std::cell::Cell;

const APP_ID: &str = "io.github.doubledecimal.Oblique";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let button = gtk::Button::builder()
        .label("Run")
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();
    let count = Cell::new(0);
    button.connect_clicked(move |button| {
        count.set(count.get() + 1);
        button.set_label(&format!("Clicked {}", count.get()))
    });

    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&button));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Oblique")
        .default_width(800)
        .default_height(600)
        .content(&view)
        .build();

    window.present();
}

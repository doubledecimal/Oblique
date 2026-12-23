use adw::prelude::*;
use gtk::glib;

use std::cell::Cell;
use std::rc::Rc;

const APP_ID: &str = "io.github.doubledecimal.Oblique";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let button = gtk::Button::builder().label("Run").build();
    let reset = gtk::Button::builder().label("Reset").build();

    let count = Rc::new(Cell::new(0));

    let run_count = Rc::clone(&count);
    button.connect_clicked(move |button| {
        run_count.set(run_count.get() + 1);
        button.set_label(&format!("Clicked {}", run_count.get()))
    });

    let run_button = button.clone();
    reset.connect_clicked(move |_| {
        count.set(0);
        run_button.set_label("Run");
    });

    let row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(12)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();
    row.append(&button);
    row.append(&reset);

    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&row));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Oblique")
        .default_width(800)
        .default_height(600)
        .content(&view)
        .build();

    window.present();
}

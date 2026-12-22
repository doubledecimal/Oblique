use adw::prelude::*;
use gtk::glib;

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
    button.connect_clicked(|button| button.set_label("Hello from Oblique!"));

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

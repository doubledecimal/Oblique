use adw::prelude::*;
use gtk::glib;
use sourceview5::prelude::*;

const APP_ID: &str = "io.github.doubledecimal.Oblique";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let buffer = sourceview5::Buffer::new(None);
    let languages = sourceview5::LanguageManager::default();
    buffer.set_language(languages.language("python3").as_ref());

    let dark = adw::StyleManager::default().is_dark();
    let scheme_name = if dark { "Adwaita-dark" } else { "Adwaita" };
    let schemes = sourceview5::StyleSchemeManager::default();
    buffer.set_style_scheme(schemes.scheme(scheme_name).as_ref());

    let editor = sourceview5::View::builder()
        .buffer(&buffer)
        .monospace(true)
        .show_line_numbers(true)
        .auto_indent(true)
        .insert_spaces_instead_of_tabs(true)
        .tab_width(4)
        .top_margin(8)
        .bottom_margin(8)
        .build();

    let output = gtk::Label::builder()
        .xalign(0.0)
        .selectable(true)
        .wrap(true)
        .build();
    output.add_css_class("monospace");

    let run = gtk::Button::builder()
        .icon_name("media-playback-start-symbolic")
        .tooltip_text("Run")
        .build();

    let run_output = output.clone();
    run.connect_clicked(move |_| {
        let (start, end) = buffer.bounds();
        let code = buffer.text(&start, &end, false);
        run_output.set_label(&code);
    });

    let cell = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();
    cell.append(&editor);
    cell.append(&output);

    let header = adw::HeaderBar::new();
    header.pack_start(&run);

    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&cell));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Oblique")
        .default_width(800)
        .default_height(600)
        .content(&view)
        .build();

    window.present();
}

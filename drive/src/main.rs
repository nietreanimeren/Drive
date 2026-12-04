use gtk::{
    Align::{Center, End},
    Application, ApplicationWindow, Orientation, Widget,
    gio::prelude::{ApplicationExt, ApplicationExtManual},
    glib::{self},
    prelude::{BoxExt, ButtonExt, Cast, GtkWindowExt, WidgetExt},
};

use crate::components::{Button::drive_btn, StackSwitcher::driveStackSwitcher};
mod components;
mod stacks;

const DRIVE_ID: &str = "com.atomsplits.Drive";

fn main() -> glib::ExitCode {
    let drive = Application::builder().application_id(DRIVE_ID).build();

    drive.connect_activate(build_ui);

    drive.run()
}

fn build_ui(app: &Application) {
    let mut widgets: Vec<Widget> = Vec::new();
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Drive")
        .build();

    let mut welcome = stacks::welcome::welcome_stack();
    let _settings_switcher = driveStackSwitcher(100, 32, 6, &mut welcome, &mut widgets);

    welcome.set_vexpand(true);
    widgets.push(welcome.clone().upcast());

    let button = drive_btn("Play".to_string(), 100, 50, 20, End, Center, &mut widgets);

    button.connect_clicked(|button| {
        button.set_label("Now Playing:");
    });

    let layout = gtk::Box::new(Orientation::Vertical, 0);
    for widget in &widgets {
        layout.append(widget);
    }
    window.set_child(Some(&layout));

    window.present();
}

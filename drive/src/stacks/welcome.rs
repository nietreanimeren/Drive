use gtk::{Label, Stack};

pub fn welcome_stack() -> Stack {
    let stack = Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::SlideRight); // customize this later

    let wlc = Label::builder().label("Welcome to Drive").build();
    stack.add_titled(&wlc, Some("Home"), "Home");

    let settings = Label::builder().label("Settings").build();
    stack.add_titled(&settings, Some("settings"), "Settings");

    stack
}

use gtk::{FilterMatch::Some, Label, Stack};

#[warn(dead_code)]
#[allow(unused)]

pub fn welcome_stack() -> Stack {
    let stack = Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::SlideRight); // customize this later

    let wlc = Label::builder().label("Welcome to Drive");

    // widget vec
    let mut widgets: Vec<Widget> = Vec::new();

    stack.add(&wlc);

    // add widgets to window
    for widget in widgets.iter_mut() {
        window.set_child(Some(widget));
    }

    return stack;
}

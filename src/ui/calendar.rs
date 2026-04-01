use dioxus::prelude::*;

#[component]
pub fn Calendar() -> Element {
    rsx! {
        div { id: "calendar",
            h1 { "Calendar" }
        }
    }
}

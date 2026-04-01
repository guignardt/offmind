use dioxus::prelude::*;

#[component]
pub fn Journal() -> Element {
    rsx! {
        div { id: "journal",
            h1 { "Journal" }
        }
    }
}

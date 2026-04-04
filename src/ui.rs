use dioxus::prelude::*;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

use crate::{
    data::db::AppDb,
    ui::{calendar::Calendar, journal::Journal, todo_list::TodoListUi},
};

mod calendar;
mod journal;
mod todo_list;

static CSS: Asset = asset!("/assets/main.css");

pub fn run() {
    launch(App);
}

enum ActivePanel {
    ToDoList,
    Journal,
    Calendar,
}

#[component]
fn App() -> Element {
    // open db
    use_context_provider::<AppDb>(|| {
        let options = SqliteConnectOptions::new()
            .filename("data.db")
            .create_if_missing(true);
        let db = futures_lite::future::block_on(SqlitePool::connect_with(options))
            .expect("failed to connect to database");
        AppDb::new(db)
    });

    rsx! {
        document::Stylesheet { href: CSS }
        Page {}
    }
}

#[component]
fn Page() -> Element {
    let active_panel: Signal<Option<ActivePanel>> = use_signal(|| None);
    let active_panel = use_context_provider(|| active_panel);
    let content = match *active_panel.read() {
        Some(ActivePanel::ToDoList) => rsx! {
            TodoListUi {}
        },
        Some(ActivePanel::Journal) => rsx! {
            Journal {}
        },
        Some(ActivePanel::Calendar) => rsx! {
            Calendar {}
        },
        None => rsx! {},
    };
    rsx! {
        div { id: "page",
            Sidebar {}
            {content}
        }
    }
}

#[component]
fn Sidebar() -> Element {
    let mut active_panel = consume_context::<Signal<Option<ActivePanel>>>();
    rsx! {
        div { id: "panel-selector",
            button { onclick: move |_| active_panel.set(Some(ActivePanel::ToDoList)), "To-Do List" }
            button { onclick: move |_| active_panel.set(Some(ActivePanel::Journal)), "Journal" }
            button { onclick: move |_| active_panel.set(Some(ActivePanel::Calendar)), "Calendar" }
        }
    }
}

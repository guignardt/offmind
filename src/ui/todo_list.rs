use dioxus::prelude::*;

use crate::data;

struct EditingTodoItemId(Option<data::TodoItemId>);

#[component]
pub fn TodoList() -> Element {
    let todo_list = consume_context::<Signal<data::TodoList>>();
    let editing_item_id = use_signal(|| EditingTodoItemId(None));
    use_context_provider(|| editing_item_id);
    let item_rsx = move |item: &data::TodoItem| {
        if editing_item_id.read().0.is_some_and(|id| item.id == id) {
            rsx! {
                EditingTodoItem { item: item.clone() }
            }
        } else {
            rsx! {
                TodoItem { item: item.clone() }
            }
        }
    };

    rsx! {
        div { id: "todo_list",
            h1 { "To-Do" }
            div {
                for item in todo_list.read().items() {
                    {item_rsx(item)}
                }
            }
            NewTodoItem {}
        }
    }
}

#[component]
pub fn TodoItem(item: data::TodoItem) -> Element {
    let mut todo_list = consume_context::<Signal<data::TodoList>>();
    let mut editing_item_id = use_context::<Signal<EditingTodoItemId>>();

    let on_complete = {
        let item = item.clone();
        move |value: Event<FormData>| {
            let item = data::TodoItem {
                completed: value.checked(),
                ..item.clone()
            };
            todo_list.write().insert(item);
        }
    };

    let on_edit = move |_| {
        editing_item_id.set(EditingTodoItemId(Some(item.id)));
    };

    let on_delete = move |_| {
        todo_list.write().remove(item.id);
    };

    rsx! {
        div { key: "todo_item_{item.id}",
            input {
                oninput: on_complete,
                r#type: "checkbox",
                checked: item.completed,
            }
            {item.description}
            button { onclick: on_edit, "Edit" }
            button { onclick: on_delete, "Delete" }
        }
    }
}

#[component]
pub fn EditingTodoItem(item: data::TodoItem) -> Element {
    let mut todo_list = consume_context::<Signal<data::TodoList>>();
    let mut editing_item_id = consume_context::<Signal<EditingTodoItemId>>();

    let on_complete = {
        let item = item.clone();
        move |value: Event<FormData>| {
            let item = data::TodoItem {
                completed: value.checked(),
                ..item.clone()
            };
            todo_list.write().insert(item);
        }
    };

    let on_edit = move |value: Event<FormData>| {
        let item = data::TodoItem {
            description: value.value(),
            ..item
        };
        todo_list.write().insert(item);
    };

    let on_done = move |_| {
        editing_item_id.set(EditingTodoItemId(None));
    };

    let on_delete = move |_| {
        todo_list.write().remove(item.id);
    };

    rsx! {
        div { key: "todo_item_{item.id}",
            input { oninput: on_complete, r#type: "checkbox" }
            input { r#type: "text", oninput: on_edit, {item.description} }
            button { onclick: on_done, "Done" }
            button { onclick: on_delete, "Delete" }
        }
    }
}

#[component]
pub fn NewTodoItem() -> Element {
    let mut todo_list = consume_context::<Signal<data::TodoList>>();
    let mut editing_item_id = consume_context::<Signal<EditingTodoItemId>>();

    let onclick = move |_| {
        let mut todo_list = todo_list.write();
        let item = data::TodoItem {
            id: todo_list.next_id(),
            description: "New To-Do Item".to_string(),
            completed: false,
        };
        info!("{}", item.id);
        editing_item_id.set(EditingTodoItemId(Some(item.id)));
        todo_list.insert(item);
    };

    rsx! {
        button { onclick, "+" }
    }
}

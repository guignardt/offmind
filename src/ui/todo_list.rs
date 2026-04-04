use dioxus::{core::SuperInto, prelude::*};

use crate::data::{
    db::AppDb,
    todo_list::{TodoItem, TodoItemId, TodoList, TodoListWritableExt},
};

#[component]
pub fn TodoListUi() -> Element {
    let db = consume_context::<AppDb>();
    let todo_list = use_signal(|| {
        futures_lite::future::block_on(TodoList::from_db(db))
            .expect("failed to read to-do list from database")
    });

    let mut editing_item_id_signal = use_signal::<Option<TodoItemId>>(|| None);
    let editing_item_id = editing_item_id_signal();

    let todo_item = |item: TodoItem| {
        let on_set_completed = move |completed| async move {
            todo_list
                .update_completed(item.id, completed)
                .await
                .unwrap_or_else(|err| {
                    error!("failed to update to-do item with ID {}: {err}", item.id)
                });
        };

        let on_set_description = (editing_item_id == Some(item.id)).then_some(
            (move |description| async move {
                todo_list
                    .update_description(item.id, description)
                    .await
                    .unwrap_or_else(|err| {
                        error!("failed to update to-do item with ID {}: {err}", item.id)
                    });
            })
            .super_into(),
        );

        let on_set_editing = move |editing: bool| {
            editing_item_id_signal.set(editing.then_some(item.id));
        };

        let on_delete = move || todo_list.delete(item.id);

        rsx! {
            TodoItemUi {
                item,
                on_set_completed,
                on_set_description,
                on_set_editing,
                on_delete,
            }
        }
    };

    rsx! {
        div { id: "todo_list",
            h1 { "To-Do" }
            div {
                for item in todo_list.read().items() {
                    {todo_item(item.clone())}
                }
            }
            NewTodoItem {
                on_new_todo_item: move || async move {
                    let id = todo_list.read().next_id();
                    let item = TodoItem {
                        id,
                        description: "".to_string(),
                        completed: false,
                    };
                    if let Err(err) = todo_list.insert(item).await {
                        error!("failed to create new to-do item: {err}");
                        return;
                    }
                    editing_item_id_signal.set(Some(id));
                },
            }
        }
    }
}

#[component]
fn TodoItemUi(
    item: TodoItem,
    on_set_completed: Callback<bool>,
    on_set_editing: Callback<bool>,
    on_set_description: Option<Callback<String>>,
    on_delete: Callback,
) -> Element {
    info!("{}", &item.description);
    let description_and_edit_button = match on_set_description {
        None => rsx! {
            {item.description}
            button { onclick: move |_| on_set_editing(true), "Edit" }
        },
        Some(cb) => rsx! {
            input {
                r#type: "text",
                oninput: move |value| {
                    info!("Inputted something");
                    cb(value.value())
                },
                onfocusout: move |_| on_set_editing(false),
                {item.description}
            }
            button { onclick: move |_| on_set_editing(false), "Done" }
        },
    };

    rsx! {
        div { key: "todo_item_{item.id}",
            input {
                oninput: move |v| on_set_completed(v.checked()),
                r#type: "checkbox",
                checked: item.completed,
            }
            {description_and_edit_button}
            button { onclick: move |_| on_delete(()), "Delete" }
        }
    }
}

#[component]
fn NewTodoItem(on_new_todo_item: Callback) -> Element {
    rsx! {
        button { onclick: move |_| on_new_todo_item(()), "Add" }
    }
}

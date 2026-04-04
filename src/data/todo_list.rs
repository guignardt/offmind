use std::collections::BTreeMap;

use dioxus::prelude::*;
use futures_lite::StreamExt;
use sqlx::{FromRow, Row, Sqlite, sqlite::SqliteRow};

use crate::data::db::AppDb;

pub struct TodoList {
    items: BTreeMap<TodoItemId, TodoItem>,
    next_id: TodoItemId,
    db: AppDb,
}

pub type TodoItemId = u32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoItem {
    pub id: TodoItemId,
    pub description: String,
    pub completed: bool,
}

impl TodoList {
    pub async fn from_db(db: AppDb) -> Result<Self> {
        let items = sqlx::query_as::<Sqlite, TodoItem>(
            "
CREATE TABLE IF NOT EXISTS todo_items (
    id INTEGER PRIMARY KEY,
    description TEXT NOT NULL,
    completed INTEGER NOT NULL
);
SELECT * FROM todo_items;
            ",
        )
        .fetch(&*db)
        .map(|item| item.map(|item| (item.id, item)))
        .try_collect()
        .await?;

        let (next_id,) = sqlx::query_as::<Sqlite, (TodoItemId,)>(
            "
CREATE TABLE IF NOT EXISTS todo_list_meta (
    next_id INTEGER NOT NULL
);
INSERT INTO todo_list_meta (next_id)
SELECT (0)
WHERE NOT EXISTS (SELECT * FROM todo_list_meta);
SELECT next_id FROM todo_list_meta;
            ",
        )
        .fetch_one(&*db)
        .await?;

        Ok(Self { items, next_id, db })
    }

    pub fn items(&self) -> impl Iterator<Item = &TodoItem> {
        self.items.values()
    }

    pub fn next_id(&self) -> TodoItemId {
        self.next_id
    }
}

pub trait TodoListWritableExt {
    fn insert(self, item: TodoItem) -> impl Future<Output = Result<()>>;

    fn update_completed(self, id: TodoItemId, completed: bool) -> impl Future<Output = Result<()>>;

    fn update_description(
        self,
        id: TodoItemId,
        description: String,
    ) -> impl Future<Output = Result<()>>;

    fn delete(self, item_id: TodoItemId) -> impl Future<Output = Result<()>>;
}

impl<W: Writable<Target = TodoList>> TodoListWritableExt for W {
    async fn insert(mut self, item: TodoItem) -> Result<()> {
        {
            let lock = self.read();
            if lock.next_id <= item.id {
                let next_id = item.id.checked_add(1).unwrap_or_else(|| {
                    warn!("to-do item IDs wrapped around to 0");
                    0
                });

                let db = lock.db.clone();
                drop(lock);
                sqlx::query(
                    "
UPDATE todo_list_meta SET next_id = ?;
                    ",
                )
                .bind(next_id)
                .execute(&*db)
                .await?;

                self.write().next_id = next_id;
            }
        };

        let db = self.read().db.clone();
        sqlx::query(
            "
INSERT INTO todo_items (id, description, completed)
VALUES (?, ?, ?);
            ",
        )
        .bind(item.id)
        .bind(&item.description)
        .bind(item.completed)
        .execute(&*db)
        .await?;

        self.write().items.insert(item.id, item);

        Ok(())
    }

    async fn update_completed(mut self, id: TodoItemId, completed: bool) -> Result<()> {
        let db = self.read().db.clone();
        sqlx::query(
            "
UPDATE todo_items SET, completed = ? WHERE id = ?;
                ",
        )
        .bind(completed)
        .bind(id)
        .execute(&*db)
        .await?;

        self.write()
            .items
            .get_mut(&id)
            .unwrap_or_else(|| panic!("no to-do item with id {}", id))
            .completed = completed;

        Ok(())
    }

    async fn update_description(mut self, id: TodoItemId, description: String) -> Result<()> {
        let db = self.read().db.clone();
        sqlx::query(
            "
UPDATE todo_items SET description = ? WHERE id = ?;
                ",
        )
        .bind(&description)
        .bind(id)
        .execute(&*db)
        .await?;

        self.write()
            .items
            .get_mut(&id)
            .unwrap_or_else(|| panic!("no to-do item with id {}", id))
            .description = description;

        Ok(())
    }

    async fn delete(mut self, item_id: TodoItemId) -> Result<()> {
        let db = self.read().db.clone();
        sqlx::query(
            "
DELETE FROM todo_items WHERE id = ?;
            ",
        )
        .bind(item_id)
        .execute(&*db)
        .await?;

        self.write()
            .items
            .remove(&item_id)
            .unwrap_or_else(|| panic!("no to-do item with id {}", item_id));

        Ok(())
    }
}

impl<'r> FromRow<'r, SqliteRow> for TodoItem {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        let id = row.try_get("id")?;
        let description = row.try_get("description")?;
        let completed = row.try_get("completed")?;
        Ok(Self {
            id,
            description,
            completed,
        })
    }
}

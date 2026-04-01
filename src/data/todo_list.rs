use std::collections::{hash_map, HashMap};

use sqlx::{sqlite::SqliteRow, FromRow, Row};
use tracing::warn;

#[derive(Debug, Clone, Default)]
pub struct TodoList {
    slots: Vec<Option<TodoItem>>,
    empty_slot_indices: Vec<usize>,
    item_indices_by_id: HashMap<TodoItemId, usize>,
    next_id: TodoItemId,
}

pub type TodoItemId = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoItem {
    pub id: TodoItemId,
    pub description: String,
    pub completed: bool,
}

impl TodoList {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            slots: Vec::with_capacity(capacity),
            empty_slot_indices: vec![],
            item_indices_by_id: HashMap::with_capacity(capacity),
            next_id: 0,
        }
    }

    pub fn from_items(items: impl IntoIterator<Item = TodoItem>, next_id: u64) -> Self {
        let items = items.into_iter();
        let mut this = Self::with_capacity(items.size_hint().0);
        for item in items {
            this.insert(item);
        }
        this.next_id = this.next_id.max(next_id);
        this
    }

    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    pub fn insert(&mut self, item: TodoItem) {
        if self.next_id <= item.id {
            self.next_id = self.next_id.checked_add(1).unwrap_or_else(|| {
                warn!("To-Do item IDs wrapped-around (please report)");
                0
            });
        }

        match self.item_indices_by_id.entry(item.id) {
            hash_map::Entry::Vacant(vacant) => {
                let idx = match self.empty_slot_indices.pop() {
                    Some(idx) => {
                        self.slots[idx] = Some(item);
                        idx
                    }
                    None => {
                        let idx = self.slots.len();
                        self.slots.push(Some(item));
                        idx
                    }
                };
                vacant.insert(idx);
            }
            hash_map::Entry::Occupied(id) => {
                self.slots[*id.get()] = Some(item);
            }
        }
    }

    pub fn remove(&mut self, id: TodoItemId) {
        let idx = self.item_indices_by_id.remove(&id).unwrap_or_else(|| {
            panic!("no To-Do List item with id {id}");
        });
        self.empty_slot_indices.push(idx);
        self.slots[idx] = None;
    }

    pub fn items(&self) -> impl Iterator<Item = &TodoItem> {
        self.slots.iter().flatten()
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

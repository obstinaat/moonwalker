use bevy::prelude::*;

pub const INVENTORY_SLOTS: usize = 28;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Logs,
}

impl ItemKind {
    pub fn display_name(self) -> &'static str {
        match self {
            ItemKind::Logs => "Logs",
        }
    }

    /// Placeholder color standing in for an item icon.
    pub fn color(self) -> Color {
        match self {
            ItemKind::Logs => Color::srgb(0.55, 0.35, 0.15),
        }
    }
}

#[derive(Resource)]
pub struct Inventory {
    pub slots: [Option<ItemKind>; INVENTORY_SLOTS],
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: [None; INVENTORY_SLOTS],
        }
    }
}

impl Inventory {
    /// Attempts to place one unit of `item` into the first empty slot.
    /// Returns false if the inventory is full.
    pub fn add_item(&mut self, item: ItemKind) -> bool {
        for slot in self.slots.iter_mut() {
            if slot.is_none() {
                *slot = Some(item);
                return true;
            }
        }
        false
    }

    pub fn is_full(&self) -> bool {
        self.slots.iter().all(|s| s.is_some())
    }
}

pub fn setup_inventory(mut commands: Commands) {
    commands.insert_resource(Inventory::default());
}

use bevy::prelude::*;

pub const MAX_LEVEL: u32 = 99;

/// RuneScape's actual XP curve: xp needed for level N.
#[derive(Resource)]
pub struct XpTable(pub Vec<u32>);

impl XpTable {
    pub fn build() -> Self {
        let mut points = 0.0_f64;
        let mut table = vec![0_u32; MAX_LEVEL as usize + 1];
        for level in 1..=MAX_LEVEL {
            table[level as usize] = (points / 4.0).floor() as u32;
            points += (level as f64 + 300.0 * 2f64.powf(level as f64 / 7.0)).floor();
        }
        Self(table)
    }

    pub fn level_for_xp(&self, xp: u32) -> u32 {
        self.0
            .iter()
            .rposition(|&needed| needed <= xp)
            .unwrap_or(1)
            .max(1) as u32
    }
}

pub struct SkillState {
    pub level: u32,
    pub xp: u32,
}

impl Default for SkillState {
    fn default() -> Self {
        Self { level: 1, xp: 0 }
    }
}

#[derive(Resource, Default)]
pub struct Skills {
    pub woodcutting: SkillState,
}

impl Skills {
    /// Adds xp to woodcutting, returning the new level if it went up.
    pub fn add_woodcutting_xp(&mut self, amount: u32, table: &XpTable) -> Option<u32> {
        self.woodcutting.xp += amount;
        let new_level = table.level_for_xp(self.woodcutting.xp);
        if new_level > self.woodcutting.level {
            self.woodcutting.level = new_level;
            Some(new_level)
        } else {
            None
        }
    }
}

pub fn setup_skills(mut commands: Commands) {
    commands.insert_resource(XpTable::build());
    commands.insert_resource(Skills::default());
}

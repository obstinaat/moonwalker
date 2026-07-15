use bevy::prelude::*;
use std::collections::VecDeque;

const MAX_MESSAGES: usize = 6;

#[derive(Resource, Default)]
pub struct MessageLog {
    pub messages: VecDeque<String>,
}

impl MessageLog {
    pub fn push(&mut self, message: impl Into<String>) {
        self.messages.push_back(message.into());
        while self.messages.len() > MAX_MESSAGES {
            self.messages.pop_front();
        }
    }
}

pub fn setup_messages(mut commands: Commands) {
    let mut log = MessageLog::default();
    log.push("Welcome to Moonwalker.");
    commands.insert_resource(log);
}

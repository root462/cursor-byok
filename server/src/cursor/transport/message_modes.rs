//! Preserves the mode selected on a paired phone when Cursor omits it.
use std::{collections::VecDeque, sync::Arc};

use parking_lot::Mutex;

use crate::cursor::protocol::proto::agent::v1::{
    self as pb, agent_client_message::Message, conversation_action::Action,
};

#[derive(Clone, Default)]
pub(crate) struct MessageModes(Arc<Mutex<VecDeque<(String, pb::AgentMode)>>>);

impl MessageModes {
    pub fn choose(&self, id: String, mode: pb::AgentMode) {
        let mut choices = self.0.lock();
        if choices.len() == 256 {
            choices.pop_front();
        }
        choices.push_back((id, mode));
    }

    pub fn fill(&self, message: &mut pb::AgentClientMessage) {
        let action = match &mut message.message {
            Some(Message::RunRequest(run)) if run.subagent_type_name.is_none() => {
                run.action.as_mut()
            }
            Some(Message::ConversationAction(action)) => Some(action),
            _ => None,
        };
        let Some(Action::UserMessageAction(action)) =
            action.and_then(|action| action.action.as_mut())
        else {
            return;
        };
        let Some(user) = action.user_message.as_mut() else {
            return;
        };
        if user.mode() == pb::AgentMode::Unspecified {
            if let Some((_, mode)) = self.0.lock().iter().find(|(id, _)| id == &user.message_id) {
                user.set_mode(*mode);
            }
        }
    }
}

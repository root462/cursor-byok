//! Reads the conversations this server ran for Cursor's own windows, which its remote control does not follow.
use crate::{
    model::{CheckpointId, ConversationId},
    store::Store,
    Result,
};

use super::{
    kept::{self, Kept},
    models::Model,
    transcript::Transcript,
};

#[derive(Clone)]
pub(super) struct LocalChats {
    store: Store,
}

impl LocalChats {
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    /// What was kept of a conversation at one checkpoint, as a phone shows it.
    pub async fn read_at(&self, id: &str, checkpoint: CheckpointId) -> Result<Option<Transcript>> {
        let id = ConversationId::new(id);
        let Some(conversation) = self.store.conversation(&id).await? else {
            return Ok(None);
        };
        let messages = self.store.load_checkpoint_messages(checkpoint).await?;
        let running = conversation.active_run_id.is_some();
        Ok(Some(kept::transcript(&messages, running)))
    }

    /// `None` when nothing was added to what was read last, or when this server never ran it.
    pub async fn read(&self, id: &str, last: Option<(CheckpointId, bool)>) -> Result<Option<Kept>> {
        let id = ConversationId::new(id);
        let Some(conversation) = self.store.conversation(&id).await? else {
            return Ok(None);
        };
        let checkpoint = conversation.current_checkpoint_id;
        let running = conversation.active_run_id.is_some();
        if last == Some((checkpoint, running)) {
            return Ok(None);
        }
        let messages = self.store.load_checkpoint_messages(checkpoint).await?;
        let model = self.store.last_model(&id).await?;
        Ok(Some(Kept {
            checkpoint,
            running,
            transcript: kept::transcript(&messages, running),
            model: model.map(|(name, label)| Model::named(String::new(), label, name)),
        }))
    }
}

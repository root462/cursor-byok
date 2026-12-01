//! Defines the channel boundary between a Run and its adapter.

use std::sync::Arc;

use tokio::sync::{mpsc, Mutex};
use tokio_util::sync::CancellationToken;

use crate::{
    model::{CanonicalMessage, CheckpointId, RunId},
    store::Store,
    Result,
};

use super::{RunCommand, RunEvent, RunHandle, RunPhaseControl};

type HistorySnapshot = (CheckpointId, Arc<[CanonicalMessage]>);

/// One committed snapshot shared by the two ends of a run's channel.
#[derive(Clone, Default)]
pub(crate) struct CheckpointHistory(Arc<Mutex<Option<HistorySnapshot>>>);

impl CheckpointHistory {
    pub(crate) async fn load(
        &self,
        store: &Store,
        id: CheckpointId,
    ) -> Result<Arc<[CanonicalMessage]>> {
        let mut snapshot = self.0.lock().await;
        if let Some((cached_id, messages)) = snapshot.as_ref() {
            if *cached_id == id {
                return Ok(messages.clone());
            }
        }
        let messages: Arc<[CanonicalMessage]> = store.load_checkpoint_messages(id).await?.into();
        *snapshot = Some((id, messages.clone()));
        Ok(messages)
    }
}

pub struct RunPort {
    pub(crate) history: CheckpointHistory,
    pub commands: mpsc::UnboundedReceiver<RunCommand>,
    pub events: mpsc::Sender<RunEvent>,
    pub(crate) phase: RunPhaseControl,
}

pub struct RunSession {
    pub(crate) history: CheckpointHistory,
    pub events: mpsc::Receiver<RunEvent>,
}

pub fn channel(run_id: RunId, capacity: usize) -> (RunPort, RunSession, RunHandle) {
    let (commands_tx, commands_rx) = mpsc::unbounded_channel();
    let (events_tx, events_rx) = mpsc::channel(capacity);
    let history = CheckpointHistory::default();
    let phase = RunPhaseControl::new();
    let cancellation = CancellationToken::new();
    let handle = RunHandle::new(run_id, phase.clone(), commands_tx, cancellation.clone());
    (
        RunPort {
            history: history.clone(),
            commands: commands_rx,
            events: events_tx,
            phase,
        },
        RunSession {
            events: events_rx,
            history,
        },
        handle,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ConversationId;

    #[tokio::test]
    async fn run_and_publisher_share_the_same_committed_snapshot() {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::connect(&format!(
            "sqlite://{}",
            directory.path().join("history.db").display()
        ))
        .await
        .unwrap();
        let checkpoint = store
            .ensure_conversation(&ConversationId::new("chat"))
            .await
            .unwrap();
        let (run, publisher, _) = channel(RunId::new("run"), 1);
        let (a, b) = tokio::join!(
            run.history.load(&store, checkpoint),
            publisher.history.load(&store, checkpoint)
        );
        assert!(Arc::ptr_eq(&a.unwrap(), &b.unwrap()));
    }
}

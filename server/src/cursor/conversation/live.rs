//! What a running turn has written but not yet kept, for the phone to follow word by word.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;

use crate::{
    cursor::{
        checkpoint::{LiveSteps, PendingSteps, StepBuffer},
        protocol::proto::agent::v1 as pb,
        tools::tool_call_result::ToolCompletion,
    },
    model::CheckpointId,
};

/// One per computer: the turns running now, by conversation.
#[derive(Clone, Default)]
pub struct LiveTurns {
    turns: Arc<Mutex<HashMap<String, Arc<Mutex<TurnState>>>>>,
}

impl LiveTurns {
    /// Registers the buffer of a turn; it leaves the map when the turn is dropped.
    pub fn start(&self, conversation_id: &str, base: CheckpointId) -> LiveTurn {
        let state = Arc::new(Mutex::new(TurnState {
            base,
            written: StepBuffer::default(),
            taken: Vec::new(),
        }));
        self.turns
            .lock()
            .insert(conversation_id.into(), state.clone());
        LiveTurn {
            conversation_id: conversation_id.into(),
            turns: self.clone(),
            state,
        }
    }

    /// Everything this turn has written, kept or not: what a phone shows of it.
    pub fn view(&self, conversation_id: &str) -> Option<LiveSteps> {
        let state = self.turns.lock().get(conversation_id).cloned()?;
        let view = state.lock().view();
        Some(view)
    }
}

/// What a turn has written so far: the steps a checkpoint took, then what is still being written.
struct TurnState {
    /// The checkpoint the turn started from.
    base: CheckpointId,
    written: StepBuffer,
    /// Steps already handed to a checkpoint, still shown until the phone reads them from there.
    taken: Vec<pb::ConversationStep>,
}

impl TurnState {
    fn view(&self) -> LiveSteps {
        let mut view = self.written.view();
        view.base = Some(self.base);
        if !self.taken.is_empty() {
            let mut steps = self.taken.clone();
            steps.append(&mut view.steps);
            view.steps = steps;
        }
        view
    }
}

/// The turn itself writes through this, so what is read is what it wrote.
pub struct LiveTurn {
    conversation_id: String,
    turns: LiveTurns,
    state: Arc<Mutex<TurnState>>,
}

impl LiveTurn {
    pub fn text_delta(&self, delta: &str) {
        self.state.lock().written.text_delta(delta);
    }

    pub fn finish_text(&self) {
        self.state.lock().written.finish_text();
    }

    pub fn thinking_delta(&self, delta: &str) {
        self.state.lock().written.thinking_delta(delta);
    }

    pub fn finish_thinking(&self, duration: Duration) {
        self.state.lock().written.finish_thinking(duration);
    }

    pub fn tool_completed(&self, completion: &ToolCompletion) {
        self.state.lock().written.tool_completed(completion);
    }

    pub fn finish_model_attempt(&self) {
        self.state.lock().written.finish_model_attempt();
    }

    pub fn discard_model_output(&self) {
        self.state.lock().written.discard_model_output();
    }

    /// Hands the steps to the checkpoint that keeps them; they stay in sight meanwhile.
    pub fn take(&self) -> PendingSteps {
        let mut state = self.state.lock();
        let taken = state.written.take();
        state.taken.extend(taken.steps.iter().cloned());
        taken
    }
}

impl Drop for LiveTurn {
    fn drop(&mut self) {
        let mut turns = self.turns.turns.lock();
        // A newer turn of the same conversation is already the one to read.
        if turns
            .get(&self.conversation_id)
            .is_some_and(|known| Arc::ptr_eq(known, &self.state))
        {
            turns.remove(&self.conversation_id);
        }
    }
}

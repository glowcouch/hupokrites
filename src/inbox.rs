use thingbuf::mpsc::Receiver;
use thiserror::Error;

use crate::Message;

/// Inbox
#[derive(Debug)]
pub struct Inbox<M: Message> {
    receiver: Receiver<M>,
}

/// This can only mean that the channel was closed
#[derive(Debug, Error)]
#[error("channel closed (no more receivers left)")]
pub struct ReceviveError;

impl<M: Message> Inbox<M> {
    pub(crate) fn new(receiver: Receiver<M>) -> Self {
        Self { receiver }
    }

    pub async fn receive(&self) -> Result<M, ReceviveError> {
        self.receiver.recv().await.ok_or(ReceviveError)
    }
}

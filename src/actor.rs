use thingbuf::mpsc::Sender;
use thiserror::Error;

use crate::Message;

/// Reference to an actor
#[derive(Debug, Clone)]
pub struct Actor<M: Message> {
    sender: Sender<M>,
}

/// This can only mean that the channel was closed
#[derive(Debug, Error)]
#[error("channel closed (sender closed it)")]
pub struct SendError;

impl<M: Message> Actor<M> {
    pub(crate) fn new(sender: Sender<M>) -> Self {
        Self { sender }
    }

    pub async fn send(&self, message: M) -> Result<(), SendError> {
        self.sender.send(message).await.map_err(|_| SendError)
    }
}

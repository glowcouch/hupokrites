use thingbuf::mpsc::Sender;

use crate::{Message, actor::SendError};

/// Like an actor, but you can only send one message
/// TODO: this should probably not be clone
#[derive(Debug, Clone)]
pub struct Question<M: Message> {
    sender: Sender<M>,
}

impl<M: Message> Question<M> {
    pub(crate) fn new(sender: Sender<M>) -> Self {
        Self { sender }
    }

    pub async fn respond(self, message: M) -> Result<(), SendError> {
        self.sender.send(message).await.map_err(|_| SendError)
    }
}

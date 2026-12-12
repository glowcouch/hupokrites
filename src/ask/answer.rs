use thingbuf::mpsc::Receiver;

use crate::{Message, inbox::ReceviveError};

/// Like an inbox, but you can only receive one message
#[derive(Debug)]
pub struct Answer<M: Message> {
    receiver: Receiver<M>,
}

impl<M: Message> Answer<M> {
    pub(crate) fn new(receiver: Receiver<M>) -> Self {
        Self { receiver }
    }

    pub async fn receive(self) -> Result<M, ReceviveError> {
        self.receiver.recv().await.ok_or(ReceviveError)
    }
}

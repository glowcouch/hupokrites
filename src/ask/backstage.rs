use thingbuf::mpsc::{Receiver, Sender, channel};

use crate::{
    Message,
    ask::{answer::Answer, question::Question},
};

/// Type used to store question data
pub(crate) struct QuestionBackstage<M: Message> {
    sender: Sender<M>,
    receiver: Receiver<M>,
}

impl<M: Message> QuestionBackstage<M> {
    pub(crate) fn new() -> Self {
        let (sender, receiver) = channel(1);
        Self { sender, receiver }
    }

    pub(crate) fn mount(self) -> (Question<M>, Answer<M>) {
        (Question::new(self.sender), Answer::new(self.receiver))
    }
}

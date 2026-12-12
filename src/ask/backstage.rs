use thingbuf::mpsc::{Receiver, Sender, channel};

use crate::{
    Message,
    ask::{answer::Answer, question::Question},
};

/// Type used to store question data
pub struct QuestionBackstage<M: Message> {
    sender: Sender<M>,
    receiver: Receiver<M>,
}

impl<M: Message> QuestionBackstage<M> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mount(self) -> (Question<M>, Answer<M>) {
        (Question::new(self.sender), Answer::new(self.receiver))
    }
}

impl<M: Message> Default for QuestionBackstage<M> {
    fn default() -> Self {
        let (sender, receiver) = channel(1);
        Self { sender, receiver }
    }
}

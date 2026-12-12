use thingbuf::mpsc::{Receiver, Sender, channel};

use crate::{Actor, Inbox, Message};

/// Type used to store actor data
pub struct Backstage<M: Message> {
    sender: Sender<M>,
    receiver: Receiver<M>,
}

impl<M: Message> Backstage<M> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn new_with_capacity(cap: usize) -> Self {
        let (sender, receiver) = channel(cap);
        Self { sender, receiver }
    }

    pub fn mount(self) -> (Actor<M>, Inbox<M>) {
        (Actor::new(self.sender), Inbox::new(self.receiver))
    }
}

impl<M: Message> Default for Backstage<M> {
    fn default() -> Self {
        Self::new_with_capacity(16)
    }
}

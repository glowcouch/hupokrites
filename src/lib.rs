#![no_std]

extern crate alloc;

mod actor;
mod ask;
mod backstage;
mod inbox;
mod play;
mod spawners;

pub use actor::Actor;
pub use ask::answer::Answer;
pub use ask::backstage::QuestionBackstage;
pub use ask::question::Question;
pub use backstage::Backstage;
pub use inbox::Inbox;
pub use play::ActorOf;
pub use play::Context;
pub use play::Play;

#[cfg(feature = "macros")]
pub use hupokrites_macros::*;

/// Basically a type alias for a bunch of things that we need for messages to implement
pub trait Message: 'static + Default + Clone {}
impl<T: 'static + Default + Clone> Message for T {}

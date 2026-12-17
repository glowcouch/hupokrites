use crate::{Actor, Inbox, Message};

pub struct Context<M: Message> {
    pub myself: Actor<M>,
}

impl<M: Message> Context<M> {
    pub fn new(myself: Actor<M>) -> Self {
        Self { myself }
    }
}

pub trait Play: Sized {
    type Msg: Message;

    #[allow(async_fn_in_trait)]
    async fn handle(self, msg: Self::Msg, ctx: &Context<Self::Msg>) -> Self;

    #[allow(async_fn_in_trait)]
    async fn run(mut self, inbox: Inbox<Self::Msg>, ctx: Context<Self::Msg>) -> () {
        loop {
            self = match inbox.receive().await {
                Ok(msg) => self.handle(msg, &ctx).await,
                Err(_) => return, // no one is listening :(
            }
        }
    }
}

/// The actor of a play implementation
pub type ActorOf<P> = Actor<<P as Play>::Msg>;

#[cfg(test)]
mod test {
    use crate::{Question, play::Play};
    use alloc::vec::Vec;

    use super::Context;

    #[allow(dead_code)]
    enum CatService {
        Open { cats: Vec<&'static str> },
        Closed,
    }

    #[derive(Debug, Default, Clone, Question)]
    #[allow(dead_code)]
    enum CatServiceMsg {
        AddCat(&'static str),
        RemoveCat(&'static str),
        #[question]
        GetACat(Question<&'static str>),
        #[default]
        Noop,
    }

    impl Play for CatService {
        type Msg = CatServiceMsg;

        async fn handle(mut self, msg: Self::Msg, _ctx: &Context<Self::Msg>) -> Self {
            match &mut self {
                CatService::Open { cats } => {
                    // close the catservice permanently if there are no cats
                    if cats.is_empty() {
                        return CatService::Closed;
                    }

                    match msg {
                        CatServiceMsg::AddCat(cat) => {
                            cats.push(cat);
                        }
                        CatServiceMsg::RemoveCat(cat) => {
                            if let Some(i) = cats.iter().position(|v| *v == cat) {
                                cats.remove(i);
                            }
                        }
                        CatServiceMsg::GetACat(question) => {
                            question.respond(cats[0]).await.ok();
                        }
                        CatServiceMsg::Noop => {}
                    }
                }
                CatService::Closed => return CatService::Closed,
            }

            self
        }
    }
}

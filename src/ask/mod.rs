use thiserror::Error;

use crate::{
    Actor, Message,
    actor::SendError,
    ask::{backstage::QuestionBackstage, question::Question},
    inbox::ReceviveError,
};

pub mod answer;
mod backstage;
pub mod question;

/// This can only mean that the channel was closed
#[derive(Debug, Error)]
pub enum AskError {
    #[error("error while sending")]
    SendError(SendError),
    #[error("error while receiving")]
    ReceiveError(ReceviveError),
}

impl<M: Message> Actor<M> {
    // TODO: vibe code a derive macro to automatically implement complex constructors so you can do
    // something like this:
    // ```rust
    // #[derive(Default, Clone, Question)]
    // enum Msg {
    //   #[question]
    //   GetCat(Question<String>, usize),
    // }
    //
    // actor.ask(Msg::get_cat(index))
    //
    // // example macro expansion
    // impl Msg {
    //     fn get_cat(index: usize) -> impl FnOnce(Question<String>) -> Msg {
    //         move |q| Msg::GetCat(q, index)
    //     }
    // }
    // ```
    //
    // where get_cat returns a function
    pub async fn ask<A: Message>(
        &self,
        make_message: impl FnOnce(Question<A>) -> M,
    ) -> Result<A, AskError> {
        let (question, answer) = QuestionBackstage::<A>::new().mount();
        let message = make_message(question);
        self.send(message).await.map_err(AskError::SendError)?;
        answer.receive().await.map_err(AskError::ReceiveError)
    }
}

#[cfg(test)]
mod test {
    use alloc::string::{String, ToString};

    use crate::{Question, backstage::Backstage};

    #[derive(Default, Clone)]
    enum Msg {
        GetCat(Question<String>),
        #[default]
        Noop,
    }

    #[tokio::test]
    async fn send_receive() {
        let (actor, inbox) = Backstage::<Msg>::new().mount();

        let ask = tokio::spawn(async move {
            actor
                .ask(Msg::GetCat)
                .await
                .expect("failed to ask question")
        });

        let answer = tokio::spawn(async move {
            match inbox.receive().await.expect("failed to receive") {
                Msg::GetCat(question) => question
                    .respond("puppycat".to_string())
                    .await
                    .expect("failed to respond"),
                Msg::Noop => {}
            }
        });

        let (a, b) = tokio::join!(ask, answer);
        a.unwrap();
        b.unwrap();
    }
}

use thiserror::Error;

use crate::{
    Actor, Message,
    actor::SendError,
    ask::{backstage::QuestionBackstage, question::Question},
    inbox::ReceviveError,
};

pub mod answer;
pub mod backstage;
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
    use crate::{Question, backstage::Backstage};

    #[derive(Default, Clone, Question)]
    enum Msg {
        #[question]
        GetCat(Question<&'static str>, usize),
        #[default]
        Noop,
    }

    #[tokio::test]
    async fn send_receive() {
        let (actor, inbox) = Backstage::<Msg>::new().mount();

        let ask = tokio::spawn(async move {
            actor
                .ask(Msg::get_cat(2))
                .await
                .expect("failed to ask question")
        });

        let answer = tokio::spawn(async move {
            let cats = alloc::vec!["puppycat", "lucky", "pocket"];

            match inbox.receive().await.expect("failed to receive") {
                Msg::GetCat(question, index) => question
                    .respond(cats[index])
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

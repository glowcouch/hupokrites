mod embassy;
mod tokio;

/// Helper to construct a backstage
#[doc(hidden)]
#[macro_export]
macro_rules! __helper {
    (@backstage) => {
        $crate::Backstage::new()
    };
    (@backstage $cap:expr) => {
        $crate::Backstage::new_with_capacity($cap)
    };
    // Usage:
    // ```rust
    // $crate::__helper!(@setup actor, inbox, ctx; $($cap)?);
    // ```
    (@setup $actor:ident, $inbox:ident, $ctx:ident; $($cap:expr)?) => {
        let ($actor, $inbox) = $crate::__helper!(@backstage $($cap)?).mount();
        let $ctx = $crate::Context::new($actor.clone());
    }
}

#[cfg(test)]
mod test {
    use crate::{Play, Question};

    pub struct Bernhardt {
        pub counter: u32,
    }

    #[derive(Debug, Default, Clone)]
    pub enum Msg {
        Increment(Question<u32>),
        #[default]
        Noop,
    }

    impl Play for Bernhardt {
        type Msg = Msg;

        async fn handle(mut self, msg: Self::Msg, _ctx: &crate::Context<Self::Msg>) -> Self {
            match msg {
                Msg::Increment(question) => {
                    self.counter += 1;
                    question.respond(self.counter).await.unwrap();
                }
                Msg::Noop => {}
            }
            self
        }
    }
}

/// Usage:
/// ```rust
/// let first_actor = spawn_emb!(MyActor::new(some_state), MyActor, Msg);
/// for _ in 0..5 {
///     let _ = spawn_emb!(MyActor::new(some_state), MyActor, Msg, spawner = my_spawner, pool_size=5);
/// }
/// ```
///
/// You may pass in a spawner, if you don't the expansion becomes async.
///
/// # Panics
///
/// This will panic if you spawn more than `pool_size` actors.
/// However, this only counts for each call site. In the above example
/// a total of 6 actors of type `MyActor` are spawned, while `pool_size`
/// is set to 5 on the second call site.
#[cfg(any(feature = "embassy", test))]
#[macro_export]
macro_rules! spawn_emb {
    (task: $type:ty, $message:ty $(, pool_size = $n:expr)?) => {
        #[::embassy_executor::task($(pool_size = $n)?)]
        async fn spawn_actor(play: $type, inbox: $crate::Inbox<$message>, ctx: $crate::Context<$message>) {
            $crate::Play::run(play, inbox, ctx).await
        }
    };
    ($play:expr, $type:ty, $message:ty $(, pool_size = $n:expr)?) => {{
        $crate::spawn_emb!(task: $type, $message $(, pool_size = $n)?);

        let (actor, inbox) = $crate::Backstage::new().mount();
        let ctx = $crate::Context::new(actor.clone());

        let spawner = embassy_executor::Spawner::for_current_executor().await;
        spawner.spawn(spawn_actor($play, inbox, ctx).unwrap());

        actor
    }};
    ($play:expr, $type:ty, $message:ty, spawner = $spawner:expr $(, pool_size = $n:expr)?) => {{
        $crate::spawn_emb!(task: $type, $message $(, pool_size = $n)?);

        let (actor, inbox) = $crate::Backstage::new().mount();
        let ctx = $crate::Context::new(actor.clone());

        $spawner.spawn(spawn_actor($play, inbox, ctx).unwrap());

        actor
    }};
}

#[cfg(test)]
mod test {
    use embassy_executor::Executor;
    use static_cell::StaticCell;

    extern crate std;

    use crate::{Actor, Play, Question};

    struct Bernhardt {
        counter: u32,
    }

    #[derive(Debug, Default, Clone)]
    enum Msg {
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

    #[test]
    fn embassy() {
        static EXECUTOR: StaticCell<Executor> = StaticCell::new();
        let executor = EXECUTOR.init(Executor::new());
        executor.run(|spawner| {
            let actor = spawn_emb!(Bernhardt { counter: 3 }, Bernhardt, Msg, spawner = spawner);

            #[embassy_executor::task]
            async fn send_msg(actor: Actor<Msg>) {
                let v = actor.ask(Msg::Increment).await.unwrap();

                assert_eq!(v, 4);

                std::process::exit(0);
            }

            spawner.spawn(send_msg(actor).unwrap());
        });
    }
}

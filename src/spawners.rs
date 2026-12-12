/// Usage:
/// ```rust
/// let first_actor = spawn_emb!(MyActor::new(some_state), MyActor, Msg);
/// let second_actor = spawn_emb!(MyActor::new(some_state), MyActor, Msg, capacity = 100);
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
    // Internal: the only arm that does real work. Spawner is a plain expr here.
    (@run $play:expr, $type:ty, $message:ty, $spawner:expr $(, capacity = $cap:expr)? $(, pool_size = $n:expr)?) => {{
        $crate::spawn_emb!(task: $type, $message $(, pool_size = $n)?);

        let (actor, inbox) = $crate::spawn_emb!(@backstage $($cap)?).mount();
        let ctx = $crate::Context::new(actor.clone());

        $spawner.spawn(spawn_actor($play, inbox, ctx).unwrap());

        actor
    }};

    (@backstage) => {
        $crate::Backstage::new()
    };
    (@backstage $cap:expr) => {
        $crate::Backstage::new_with_capacity($cap)
    };

    (task: $type:ty, $message:ty $(, pool_size = $n:expr)?) => {
        #[::embassy_executor::task($(pool_size = $n)?)]
        async fn spawn_actor(play: $type, inbox: $crate::Inbox<$message>, ctx: $crate::Context<$message>) {
            $crate::Play::run(play, inbox, ctx).await
        }
    };

    // Explicit spawner.
    ($play:expr, $type:ty, $message:ty, spawner = $spawner:expr $(, $($rest:tt)*)?) => {
        $crate::spawn_emb!(@run $play, $type, $message, $spawner $(, $($rest)*)?)
    };

    // No spawner: use the current executor's.
    ($play:expr, $type:ty, $message:ty $(, $($rest:tt)*)?) => {
        $crate::spawn_emb!(
            @run $play, $type, $message,
            ::embassy_executor::Spawner::for_current_executor().await
            $(, $($rest)*)?
        )
    };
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
            let actor = spawn_emb!(
                Bernhardt { counter: 3 },
                Bernhardt,
                Msg,
                spawner = spawner,
                capacity = 2,  // just to test the macro
                pool_size = 2  // just to test the macro
            );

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

/// Usage:
/// ```ignore
/// let first_actor = spawn_tokio!(MyActor::new(some_state), MyActor, Msg);
/// let second_actor = spawn_tokio!(MyActor::new(some_state), MyActor, Msg, capacity = 100);
/// ```
#[cfg(any(feature = "tokio", test))]
#[macro_export]
macro_rules! spawn_tokio {
    ($play:expr, $type:ty, $message:ty $(, capacity = $cap:expr)?) => {{
        $crate::__helper!(@setup actor, inbox, ctx; $($cap)?);

        ::tokio::spawn($crate::Play::run($play, inbox, ctx));

        actor
    }};
}

#[cfg(test)]
mod test {
    use crate::spawners::test::{Bernhardt, Msg};

    extern crate std;

    #[tokio::test]
    async fn tokio() {
        let actor = spawn_tokio!(
            Bernhardt { counter: 3 },
            Bernhardt,
            Msg,
            capacity = 2 // just to test the macro
        );

        let v = actor.ask(Msg::Increment).await.unwrap();

        assert_eq!(v, 4);
    }
}

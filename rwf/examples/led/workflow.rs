use std::{
    pin::Pin,
    sync::Arc,
};
use tokio::{
    self,
    sync::Mutex,
    time::{sleep, Duration}
};
use rwf::{Step, step};

pub trait OnT {
    fn on(&mut self);
}

pub trait OffT {
    fn off(&mut self);
}

pub trait CountT {
    fn count(&self) -> u32;

    fn max_count(&self) -> u32;

    fn increment(&mut self);

    fn is_done(&self) -> bool {
        self.count() >= self.max_count()
    }
}

trait LedT: OnT + OffT + CountT {}

impl<T: OnT + OffT + CountT> LedT for T {}

#[step]
pub fn on(context: OnT) -> LedT {
    {
        let mut context = context.lock().await;
        context.on();
    }
    sleep(Duration::from_secs(1)).await;
    Some(off())
}

#[step]
pub fn off(context: OffT + CountT) -> LedT {
    {
        let mut context = context.lock().await;
        context.off();
    }
    sleep(Duration::from_secs(1)).await;
    let mut context = context.lock().await;
    context.increment();
    if context.is_done() {
        None
    } else {
        Some(on())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use tokio::sync::Mutex;
    use super::*;

    struct TestContext {}

    impl OnT for TestContext {
        fn on(&mut self) {}
    }

    impl OffT for TestContext {
        fn off(&mut self) {}
    }

    impl CountT for TestContext {
        fn count(&self) -> u32 {
            1
        }

        fn max_count(&self) -> u32 {
            3
        }

        fn increment(&mut self) {}
    }

    #[tokio::test]
    async fn test_on_to_off() {
        let context = Arc::new(Mutex::new(TestContext {}));
        let next_step = on().handle(context).await;
        assert_eq!(next_step.unwrap().name(), "off");
    }

    #[tokio::test]
    async fn test_off_to_on() {
        let context = Arc::new(Mutex::new(TestContext {}));
        let next_step = off().handle(context).await;
        assert_eq!(next_step.unwrap().name(), "on");
    }
}

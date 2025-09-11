use std::{
    pin::Pin,
    sync::Arc,
};
use futures::Future;
use tokio::sync::Mutex;

pub struct Step<C> {
    name: &'static str,
    handler: fn (context: Arc<Mutex<C>>) -> Pin<Box<dyn Future<Output = Option<Step<C>>> + Send>>,
}

impl<C> Step<C> {
    pub fn new(
        name: &'static str,
        handler: fn (context: Arc<Mutex<C>>) -> Pin<Box<dyn Future<Output = Option<Step<C>>> + Send>>
    ) -> Self {
        Step {
            name,
            handler,
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn handle(&self, context: Arc<Mutex<C>>) -> Pin<Box<dyn Future<Output = Option<Step<C>>> + Send>> {
        (self.handler)(context)
    }
}

pub async fn start_workflow<C>(initial_step: Step<C>, context: Arc<Mutex<C>>) {
    let mut current_step = Some(initial_step);
    while let Some(step) = current_step {
        current_step = step.handle(context.clone()).await;
    }
}

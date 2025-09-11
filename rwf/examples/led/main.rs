mod workflow;
mod context;

use std::sync::Arc;
use tokio::{
    sync::Mutex,
    time,
};
use rwf::start_workflow;
use workflow::{on, CountT};
use context::LedContext;

#[tokio::main]
async fn main() {
    let context = Arc::new(Mutex::new(LedContext::new()));
    tokio::spawn(start_workflow(on(), context.clone()));
    loop {
        let context = context.lock().await;
        println!("led on: {}", context.led_on());
        if context.is_done() {
            break;
        }
        else {
            drop(context);
        }
        time::sleep(time::Duration::from_millis(250)).await;
    }
}

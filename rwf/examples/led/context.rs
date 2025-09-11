use crate::workflow::{OnT, OffT, CountT};

pub struct LedContext {
    led_on: bool,
    count: u32,
}

impl LedContext {
    pub fn new() -> Self {
        LedContext {
            led_on: false,
            count: 0,
        }
    }

    pub fn led_on(&self) -> bool {
        self.led_on
    }
}

impl OnT for LedContext {
    fn on(&mut self) {
        self.led_on = true;
    }
}

impl OffT for LedContext {
    fn off(&mut self) {
        self.led_on = false;
    }
}

impl CountT for LedContext {
    fn count(&self) -> u32 {
        self.count
    }

    fn max_count(&self) -> u32 {
        3
    }

    fn increment(&mut self) {
        self.count += 1;
    }
}

mod sample;
use super::{World, config};
use std::time::{Duration, Instant};

pub fn pressure(world: &dyn World, config: &config::Config) {
    let start = Instant::now();
    let mut low = sample::low(world, config);
    while let Some(remaining) = config.wake_up_interval.checked_sub(start.elapsed()) {
        if remaining.is_zero() {
            break;
        }
        std::thread::sleep(remaining.min(Duration::from_secs(5)));
        let now = sample::low(world, config);
        if sample::crossed(&low, &now) {
            println!("janise: filesystem crossed emergency threshold; waking early");
            break;
        }
        low = now;
    }
}

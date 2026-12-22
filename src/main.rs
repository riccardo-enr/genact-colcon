//! A colcon module for genact: pretend to build a ROS 2 workspace.
mod colcon;
mod io;

use std::sync::atomic::Ordering;

use clap::Parser;
use genact::args::AppConfig;
use genact::modules::{ALL_MODULES, Module};
use genact::{INSTANT_PRINT_LINES, MODULES_RAN, SPEED_FACTOR};
use rand::seq::IndexedRandom;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let config = AppConfig::parse();
    *SPEED_FACTOR.lock().await = config.speed_factor;
    INSTANT_PRINT_LINES.store(config.instant_print_lines, Ordering::SeqCst);

    // colcon always runs; `-m` mixes in modules of genact itself.
    let mut modules: Vec<&dyn Module> = vec![&colcon::Colcon];
    for name in &config.modules {
        modules.push(ALL_MODULES[name.as_str()].as_ref());
    }

    while !config.should_exit() {
        let module = modules.choose(&mut rand::rng()).unwrap();
        module.run(&config).await;
        MODULES_RAN.fetch_add(1, Ordering::SeqCst);
    }
}

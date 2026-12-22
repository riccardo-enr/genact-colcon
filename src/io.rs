//! Terminal output. genact keeps its own version of these private.
use std::io::{Write, stdout};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use genact::{INSTANT_PRINT_LINES, SPEED_FACTOR};

static SLEEPS: AtomicU32 = AtomicU32::new(0);

/// Sleep for `ms`, scaled by `--speed-factor` and skipped by `--instant-print-lines`.
pub async fn csleep(ms: u64) {
    if SLEEPS.fetch_add(1, Ordering::SeqCst) < INSTANT_PRINT_LINES.load(Ordering::SeqCst) {
        return;
    }
    let speed_factor = *SPEED_FACTOR.lock().await;
    tokio::time::sleep(Duration::from_millis((ms as f32 / speed_factor) as u64)).await;
}

pub fn print(s: &str) {
    print!("{s}");
    stdout().flush().unwrap();
}

pub fn newline() {
    print("\r\n");
}

pub fn erase_line() {
    print("\x1b[2K\x1b[0G");
}

pub fn get_terminal_width() -> usize {
    terminal_size::terminal_size().map_or(80, |(width, _)| width.0.into())
}

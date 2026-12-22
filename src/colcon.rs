//! Pretend to build a ROS 2 workspace with colcon
use async_trait::async_trait;
use rand::seq::IndexedRandom;
use rand::{RngExt, rng};

use genact::args::AppConfig;
use genact::modules::Module;

use crate::io::{csleep, erase_line, get_terminal_width, newline, print};

const ROS_PACKAGES: &str = include_str!("../data/ros_packages.txt");

/// Time between two updates of the status line.
const TICK_MS: u64 = 100;

const WARNINGS: &[&str] = &[
    "warning: unused parameter 'msg' [-Wunused-parameter]",
    "warning: unused variable 'qos' [-Wunused-variable]",
    "warning: comparison of integer expressions of different signedness: 'int' and 'size_t' [-Wsign-compare]",
    "warning: 'rclcpp::Node::SharedPtr node' shadows a member of 'this' [-Wshadow]",
];

/// A package that is being built.
struct Job {
    name: &'static str,
    elapsed_ms: u64,
    total_ms: u64,
}

impl Job {
    fn status(&self) -> String {
        format!(
            "[{}:{}% - {}]",
            self.name,
            100 * self.elapsed_ms / self.total_ms,
            format_running(self.elapsed_ms)
        )
    }
}

/// Split into the "1h 2min " prefix, which is empty under a minute, and the seconds.
fn split_duration(ms: u64) -> (String, f64) {
    let minutes = ms / 60_000;
    let seconds = (ms % 60_000) as f64 / 1000.0;
    let prefix = match (minutes / 60, minutes % 60) {
        (0, 0) => String::new(),
        (0, m) => format!("{m}min "),
        (h, m) => format!("{h}h {m}min "),
    };
    (prefix, seconds)
}

/// Duration in the status line: always one decimal.
fn format_running(ms: u64) -> String {
    let (prefix, seconds) = split_duration(ms);
    format!("{prefix}{seconds:.1}s")
}

/// Duration of finished work: fewer decimals the longer it took.
fn format_finished(ms: u64) -> String {
    let (prefix, seconds) = split_duration(ms);
    if !prefix.is_empty() {
        format!("{prefix}{}s", seconds as u64)
    } else if seconds < 10.0 {
        format!("{seconds:.2}s")
    } else {
        format!("{seconds:.1}s")
    }
}

/// Join as many blocks as fit into `width`, with dots if some are left out.
fn fit_blocks(blocks: &[String], width: usize) -> String {
    for n in (1..=blocks.len()).rev() {
        let dots = if n < blocks.len() { " ..." } else { "" };
        let line = blocks[..n].join(" ") + dots;
        if line.len() < width {
            return line;
        }
    }
    String::new()
}

fn package_word(count: usize) -> &'static str {
    if count == 1 { "package" } else { "packages" }
}

fn print_line(line: String) {
    print(&line);
    newline();
}

pub struct Colcon;

#[async_trait(?Send)]
impl Module for Colcon {
    fn name(&self) -> &'static str {
        "colcon"
    }

    fn signature(&self) -> String {
        "colcon build --symlink-install".to_string()
    }

    async fn run(&self, appconfig: &AppConfig) {
        let mut rng = rng();
        let num_packages = rng.random_range(20..80);
        let num_workers = rng.random_range(4..=12);
        let packages: Vec<&'static str> = ROS_PACKAGES.lines().collect();
        let mut queue: Vec<&'static str> =
            packages.sample(&mut rng, num_packages).copied().collect();

        let mut running: Vec<Job> = vec![];
        let mut with_stderr: Vec<&str> = vec![];
        let mut finished = 0;
        let mut elapsed_ms = 0;

        while finished < num_packages {
            erase_line();

            // Report the packages that are done.
            let (done, ongoing): (Vec<Job>, Vec<Job>) = running
                .into_iter()
                .partition(|job| job.elapsed_ms >= job.total_ms);
            running = ongoing;
            for job in done {
                if rng.random_bool(0.1) {
                    let line = rng.random_range(10..500);
                    let column = rng.random_range(5..80);
                    let warning = WARNINGS.choose(&mut rng).unwrap_or(&"");
                    print_line(format!("--- stderr: {}", job.name));
                    print_line(format!(
                        "/ros2_ws/src/{name}/src/{name}.cpp:{line}:{column}: {warning}",
                        name = job.name
                    ));
                    print_line("---".to_string());
                    with_stderr.push(job.name);
                }
                let duration = format_finished(job.total_ms);
                print_line(format!("Finished <<< {} [{duration}]", job.name));
                finished += 1;
            }

            // Start new packages on the free workers.
            while running.len() < num_workers
                && let Some(name) = queue.pop()
            {
                print_line(format!("Starting >>> {name}"));
                // Most packages are quick, a few take long.
                let total_ms = if rng.random_bool(0.2) {
                    rng.random_range(15_000..75_000)
                } else {
                    rng.random_range(500..12_000)
                };
                running.push(Job {
                    name,
                    elapsed_ms: 0,
                    total_ms,
                });
            }

            let mut blocks = vec![
                format!("[{}]", format_running(elapsed_ms)),
                format!("[{finished}/{num_packages} complete]"),
            ];
            if running.len() > 1 {
                blocks.push(format!("[{} ongoing]", running.len()));
            }
            blocks.extend(running.iter().map(Job::status));
            print(&fit_blocks(&blocks, get_terminal_width()));

            csleep(TICK_MS).await;
            elapsed_ms += TICK_MS;
            for job in &mut running {
                job.elapsed_ms += TICK_MS;
            }

            if appconfig.should_exit() {
                newline();
                return;
            }
        }

        erase_line();
        newline();
        print_line(format!(
            "Summary: {num_packages} {} finished [{}]",
            package_word(num_packages),
            format_finished(elapsed_ms)
        ));
        if !with_stderr.is_empty() {
            with_stderr.sort_unstable();
            print_line(format!(
                "  {} {} had stderr output: {}",
                with_stderr.len(),
                package_word(with_stderr.len()),
                with_stderr.join(" ")
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_match_colcon() {
        assert_eq!(format_finished(640), "0.64s");
        assert_eq!(format_finished(55_200), "55.2s");
        assert_eq!(format_finished(69_000), "1min 9s");
        assert_eq!(format_finished(3_723_000), "1h 2min 3s");
        assert_eq!(format_running(69_100), "1min 9.1s");
    }

    #[test]
    fn status_line_fits_the_terminal() {
        let blocks = ["[1.0s]", "[0/2 complete]", "[rclcpp:5% - 1.0s]"].map(String::from);
        assert_eq!(
            fit_blocks(&blocks, 80),
            "[1.0s] [0/2 complete] [rclcpp:5% - 1.0s]"
        );
        assert_eq!(fit_blocks(&blocks, 30), "[1.0s] [0/2 complete] ...");
        assert_eq!(fit_blocks(&blocks, 3), "");
    }
}

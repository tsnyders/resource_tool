use std::env;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sysinfo::{Disks, System};

fn print_help() {
    println!("resource_tool - simple system resource monitor");
    println!();
    println!("Usage:");
    println!("  resource_tool [options]");
    println!();
    println!("Options:");
    println!("  -i, --interval <seconds>   Refresh interval in seconds (default 1.0)");
    println!("  -n, --iterations <count>   Number of snapshots to take (default: infinite)");
    println!("  -t, --top <count>          Top processes to show (default 5)");
    println!("  -h, --help                 Show this help");
}

fn parse_f64(value: &str, name: &str) -> f64 {
    match value.parse::<f64>() {
        Ok(v) if v > 0.0 => v,
        _ => {
            eprintln!("Invalid {name}: {value}");
            std::process::exit(2);
        }
    }
}

fn parse_usize(value: &str, name: &str) -> usize {
    match value.parse::<usize>() {
        Ok(v) if v > 0 => v,
        _ => {
            eprintln!("Invalid {name}: {value}");
            std::process::exit(2);
        }
    }
}

fn format_kib(kib: u64) -> String {
    let gib = kib as f64 / 1024.0 / 1024.0;
    format!("{gib:.2} GiB")
}

fn format_bytes(bytes: u64) -> String {
    let gib = bytes as f64 / 1024.0 / 1024.0 / 1024.0;
    format!("{gib:.2} GiB")
}

fn print_snapshot(system: &System, disks: &Disks, top_n: usize) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_else(|_| Duration::from_secs(0))
        .as_secs();

    println!("Time: {now}");
    println!(
        "CPU: {:.1}% ({} cores)",
        system.global_cpu_info().cpu_usage(),
        system.cpus().len()
    );
    println!(
        "Memory: {} used / {} total | Swap: {} used / {} total",
        format_kib(system.used_memory()),
        format_kib(system.total_memory()),
        format_kib(system.used_swap()),
        format_kib(system.total_swap())
    );

    println!("Disks:");
    for disk in disks.list() {
        let total = disk.total_space();
        let avail = disk.available_space();
        let used = total.saturating_sub(avail);
        println!(
            "  {}: {} used / {} total",
            disk.mount_point().display(),
            format_bytes(used),
            format_bytes(total)
        );
    }

    let mut processes: Vec<_> = system.processes().values().collect();
    processes.sort_by(|a, b| b.cpu_usage().partial_cmp(&a.cpu_usage()).unwrap());

    println!("Top processes (CPU):");
    for proc in processes.into_iter().take(top_n) {
        let mem = format_kib(proc.memory());
        println!(
            "  {:>5.1}% {:>8}  {}",
            proc.cpu_usage(),
            mem,
            proc.name()
        );
    }
    println!();
}

fn main() {
    let mut interval = 1.0_f64;
    let mut iterations: Option<usize> = None;
    let mut top_n = 5_usize;

    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-i" | "--interval" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Missing value for --interval");
                    std::process::exit(2);
                }
                interval = parse_f64(&args[i], "interval");
            }
            "-n" | "--iterations" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Missing value for --iterations");
                    std::process::exit(2);
                }
                iterations = Some(parse_usize(&args[i], "iterations"));
            }
            "-t" | "--top" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Missing value for --top");
                    std::process::exit(2);
                }
                top_n = parse_usize(&args[i], "top");
            }
            "-h" | "--help" => {
                print_help();
                return;
            }
            other => {
                eprintln!("Unknown option: {other}");
                print_help();
                std::process::exit(2);
            }
        }
        i += 1;
    }

    let mut system = System::new_all();
    let mut disks = Disks::new_with_refreshed_list();
    let mut remaining = iterations.unwrap_or(usize::MAX);

    loop {
        system.refresh_all();
        disks.refresh();
        print_snapshot(&system, &disks, top_n);
        remaining = remaining.saturating_sub(1);
        if remaining == 0 {
            break;
        }
        thread::sleep(Duration::from_secs_f64(interval));
    }
}

use std::{env, thread};
use sysinfo::{System, MINIMUM_CPU_UPDATE_INTERVAL};

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn format_uptime(total_seconds: u64) -> String {
    let days = total_seconds / 86_400;
    let hours = (total_seconds % 86_400) / 3_600;
    let minutes = (total_seconds % 3_600) / 60;
    let seconds = total_seconds % 60;

    format!("{days}d {hours}h {minutes}m {seconds}s")
}

fn format_bytes(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    format!("{:.2} GiB", bytes as f64 / GIB)
}

fn host_name() -> String {
    System::host_name().unwrap_or_else(|| "Unknown".to_string())
}

fn os_info() -> String {
    let name = System::name().unwrap_or_else(|| capitalize(env::consts::OS));
    let version = System::os_version().unwrap_or_default();

    if version.is_empty() {
        name
    } else {
        format!("{name} {version}")
    }
}

fn main() {
    let mut sys = System::new_all();

    // CPU usage needs two refreshes with a short pause between them.
    thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let physical_cores = System::physical_core_count();
    let logical_cores = sys.cpus().len();

    let cpu_brand = sys
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    let cpu_mhz = sys.cpus().first().map(|cpu| cpu.frequency()).unwrap_or(0);

    println!("==============================");
    println!("        SYSTEM IDENTITY       ");
    println!("==============================");

    println!("Host name      : {}", host_name());
    println!("OS             : {}", os_info());

    if let Some(kernel) = System::kernel_version() {
        println!("Kernel         : {kernel}");
    }

    println!("Architecture   : {}", env::consts::ARCH);
    println!("Uptime         : {}", format_uptime(System::uptime()));

    println!();
    println!("CPU            : {cpu_brand}");

    match physical_cores {
        Some(count) => println!("Physical cores : {count}"),
        None => println!("Physical cores : Unknown"),
    }

    println!("Logical cores  : {logical_cores}");

    if cpu_mhz > 0 {
        println!("CPU frequency  : {cpu_mhz} MHz");
    }

    println!("CPU usage      : {:.1}%", sys.global_cpu_usage());

    println!();
    println!("Total memory   : {}", format_bytes(sys.total_memory()));
    println!("Used memory    : {}", format_bytes(sys.used_memory()));
    println!("Total swap     : {}", format_bytes(sys.total_swap()));
}

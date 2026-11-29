use std::fs;

fn read_trim(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn main() {
    let command = std::env::args().nth(1).unwrap_or_else(|| "status".into());
    match command.as_str() {
        "status" => status(),
        "help" | "--help" | "-h" => println!("NOVA Boost\n\nUsage: nova-boost [status|help]\n\nStatus reporting is read-only. This initial release does not overclock hardware or change system settings."),
        other => { eprintln!("Unknown command: {other}\nRun nova-boost help."); std::process::exit(2); }
    }
}

fn status() {
    println!("NOVA Boost — hardware status\n");
    let cpuinfo = read_trim("/proc/cpuinfo").unwrap_or_default();
    let model = cpuinfo.lines().find_map(|line| line.strip_prefix("model name").map(|v| v.trim_start_matches([' ', '\t', ':'])));
    println!("CPU: {}", model.unwrap_or("not reported"));
    let mem = read_trim("/proc/meminfo").unwrap_or_default();
    for key in ["MemTotal:", "MemAvailable:", "SwapTotal:", "SwapFree:"] {
        if let Some(line) = mem.lines().find(|line| line.starts_with(key)) { println!("{line}"); }
    }
    let governor = fs::read_dir("/sys/devices/system/cpu")
        .ok()
        .and_then(|entries| entries.filter_map(Result::ok).find_map(|entry| read_trim(&format!("{}/cpufreq/scaling_governor", entry.path().display()))));
    println!("CPU governor: {}", governor.as_deref().unwrap_or("not exposed by kernel"));
    let mut intel_gpu = false;
    if let Ok(devices) = fs::read_dir("/sys/bus/pci/devices") {
        for device in devices.flatten() {
            let vendor = read_trim(&format!("{}/vendor", device.path().display()));
            let class = read_trim(&format!("{}/class", device.path().display()));
            if vendor.as_deref() == Some("0x8086") && class.as_deref().is_some_and(|c| c.starts_with("0x03")) {
                intel_gpu = true;
                println!("Intel graphics device: {}", device.file_name().to_string_lossy());
            }
        }
    }
    println!("Intel GPU detected: {}", if intel_gpu { "yes" } else { "not detected" });
    println!("\nN4120 note: this locked processor cannot be conventionally multiplier-overclocked. NOVA never changes voltage, firmware, or thermal protections.");
    println!("Gaming note: install GameMode if desired and launch supported games with gamemoderun -- <game command>. This initial command only reports status.");
}

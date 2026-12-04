mod procs;
use anyhow::Result;
use std::collections::HashSet;
use std::thread;
use sysinfo::{Disks, System};

fn main() -> Result<()> {
    let mut sys = System::new_all()?;

    thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_all();

    println!("CPU: {:.1}%", sys.global_cpu_usage());

    let gb = 1_073_741_824.0;
    let usada = sys.used_memory() as f64 / gb;
    let total = sys.total_memory() as f64 / gb;
    println!("RAM: {:.2} / {:.2} GB", usada, total);

    let disks = Disks::new_with_refreshed_list()?;
    let mut vistos = HashSet::new();
    for disk in &disks {
        let nombre = disk.name().to_string_lossy().into_owned();
        // insert devuelve false si ya estaba: ese disco ya se mostró
        if !vistos.insert(nombre) {
            continue;
        }
        let libre = disk.available_space() as f64 / gb;
        let total = disk.total_space() as f64 / gb;
        println!("Disco {:?}: {:.1} GB libres de {:.1} GB", disk.mount_point(), libre, total);
    }

    println!("\nTop 10 procesos por CPU:");
    println!("{:<8} {:<25} {:>7} {:>9}", "PID", "Proceso", "CPU", "RAM");
    for p in procs::top_processes(&sys, 10) {
        println!("{:<8} {:<25} {:>6.1}% {:>6} MB", p.pid, p.name, p.cpu, p.mem_mb);
    }

    Ok(())
}

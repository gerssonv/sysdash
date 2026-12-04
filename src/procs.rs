use sysinfo::System;

pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub mem_mb: u64,
}

pub fn top_processes(sys: &System, n: usize) -> Vec<ProcInfo> {
    let mi_pid = std::process::id();

    let mut procs: Vec<ProcInfo> = sys
        .processes()
        .values()
        .filter(|p| p.pid().as_u32() != mi_pid)
        .map(|p| ProcInfo {
            pid: p.pid().as_u32(),
            name: p.name().to_string_lossy().into_owned(),
            cpu: p.cpu_usage(),
            mem_mb: p.memory() / 1024 / 1024,
        })
        .collect();

    procs.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));
    procs.truncate(n);
    procs
}

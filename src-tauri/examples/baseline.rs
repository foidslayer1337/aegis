use sysinfo::{Networks, System};

fn main() {
    let mut system = System::new().expect("system");
    system.refresh_memory();
    system.refresh_cpu_all();
    let interfaces = Networks::new_with_refreshed_list().expect("networks");
    assert!(system.total_memory() > 0);
    assert!(!system.cpus().is_empty());
    assert!(!interfaces.is_empty());
    println!("System memory, CPUs and network adapters available");
}

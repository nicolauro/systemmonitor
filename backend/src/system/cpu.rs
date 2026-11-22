use sysinfo::System;

pub fn get_cpu_usage() -> f32 {
    let mut system = System::new()
        .expect("Error, System::new, cpu.rs");

    system.refresh_cpu_usage();

    std::thread::sleep(
        std::time::Duration::from_millis(500)
    );

    system.refresh_cpu_usage();

    //return wenn ohne ;
    system.global_cpu_usage()
}
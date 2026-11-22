use sysinfo::System;

pub fn get_cpu_usage() -> Result<f32, Box<dyn std::error::Error + Send + Sync>> {
    let mut system = System::new()?;

    system.refresh_cpu_usage();

    std::thread::sleep(
        std::time::Duration::from_millis(500)
    );

    system.refresh_cpu_usage();

    //return wenn ohne ;
    Ok(system.global_cpu_usage())
}
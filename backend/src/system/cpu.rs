use sysinfo::System;

pub fn get_cpu_usage(system: &mut System) -> f32 {
    system.refresh_cpu_usage();
    //return wenn ohne ;
    system.global_cpu_usage()
}
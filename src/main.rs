use whoami_ex::{OsInfo, SteamInfo};

fn main() {
    println!("Hello, world!");

    let os_info = OsInfo::default();
    println!("{}", os_info.username().unwrap_or_default());
    println!("{}", os_info.real_name().unwrap_or_default());
    println!("{:?}", os_info.compatibility_layer());
    println!("{:?}", os_info.virtualization());
    println!("{:?}", os_info.distro());
}

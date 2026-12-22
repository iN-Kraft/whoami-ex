use whoami_ex::{OsInfo, SteamInfo};

fn main() {
    println!("Hello, world!");

    let steam_info = SteamInfo::default();
    for id in steam_info.user_ids() {
        println!("{id}");
    }

    let os_info = OsInfo::default();
    println!("{}", os_info.username().unwrap_or_default());
    println!("{}", os_info.real_name().unwrap_or_default());
    println!("{:?}", os_info.compatibility_layer());
    println!("{:?}", os_info.virtualization());
    println!("{:?}", os_info.distro());
}

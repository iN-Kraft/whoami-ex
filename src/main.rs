use whoami_ex::{OsInfo, SteamInfo};

fn main() {
    println!("Hello, world!");

    let steam_info = SteamInfo::default();
    println!("Native: {}, Flatpak: {}, Snap: {}, Custom: {}", steam_info.is_native(), steam_info.is_flatpak(), steam_info.is_snap(), steam_info.is_custom());

    let os_info = OsInfo::default();
    println!("{}", os_info.username().unwrap_or_default());
    println!("{}", os_info.real_name().unwrap_or_default());
    println!("{:?}", os_info.compatibility_layer());
    println!("{:?}", os_info.virtualization());
    println!("{:?}", os_info.distro());
}

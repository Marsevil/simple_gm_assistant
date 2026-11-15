#[cfg(not(target_os = "android"))]
fn main() {
    use simple_gm_assistant::desktop;

    desktop::launch_desktop();
}

#[cfg(target_os = "android")]
fn main() {
    use std::process::exit;

    log::error!("No main function implemented for that platform");

    exit(1);
}

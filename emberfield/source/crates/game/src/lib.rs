mod cavern;
mod display;
/// One game and one camera mode. Historical profile IO is not linked.
pub fn run() {
    cavern::run();
}
#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    run();
}

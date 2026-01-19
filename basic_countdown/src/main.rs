use std::thread::sleep;
use std::time::Duration;

fn main() {
    let mut i = 5;
    println!("Starting countdown...");
    while i > 0 {
        println!("{} seconds remaining...", i);
        sleep(Duration::from_secs(1));
        i -= 1;
    }
    println!("Countdown finished succesfully!");
}
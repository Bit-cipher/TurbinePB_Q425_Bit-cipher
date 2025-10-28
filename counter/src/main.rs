use std::{thread, time};

fn main() {
    let mut count = 0;

    println!("Automatic Counter Program");

    loop {
        println!("Count: {}", count);
        count += 1;

        // wait for 1 second before the next count
        thread::sleep(time::Duration::from_secs(1));
    }
}

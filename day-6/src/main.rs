use std::io;

fn main() {
    println!("Pick a number from 1 to 3:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let pick: i32 = input.trim().parse().unwrap();

    match pick {
        1 => println!("Full speed ahead!"),
        2 => println!("Drop anchor."),
        3 => println!("Abandon ship!"),
        _ => println!("Unknown order, Captain."),
    }
}

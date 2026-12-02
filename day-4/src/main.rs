use std::io;

fn main() {
    let password = "captain";

    loop {
        println!("Enter the password:");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        if input.trim() == password {
            println!("Access granted. Welcome aboard!");
            break;
        } else {
            println!("Access denied.");
        }
    }
}

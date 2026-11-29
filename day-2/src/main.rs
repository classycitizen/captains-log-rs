use std::io;

fn main() {
  println!("What year were you born?");

  let mut input = String::new();
  io::stdin().read_line(&mut input).unwrap();

  let year: i32 = input.trim().parse().unwrap();
  let age = 2026 - year;

  println!("You are about {} years old.", age);
  println!("(Year is fixed at 2026.)");
}

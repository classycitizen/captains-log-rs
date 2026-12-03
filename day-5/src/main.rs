use std::io;

fn read_number() -> f64 {
  let mut input = String::new();
  io::stdin().read_line(&mut input).unwrap();
  input.trim().parse().unwrap()
}

fn add(a: f64, b: f64) -> f64 {
  a + b
}

fn main() {
  println!("First number:");
  let a = read_number();

  println!("Second number:");
  let b = read_number();

  println!("Answer: {}", add(a, b));
}

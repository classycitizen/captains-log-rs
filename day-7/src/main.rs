fn main() {
    let mut ram: Vec<u8> = vec![0; 16];

    ram[3] = 42;
    ram[5] = 255;
    ram[5] = ram[5].wrapping_add(1);

    println!("Address 3 holds {}", ram[3]);
    println!("Address 5 holds {}", ram[5]);
    println!("{:?}", ram);
}

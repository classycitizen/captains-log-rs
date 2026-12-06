struct Cpu {
    a: u8,
    b: u8,
    pc: u16,
}

fn main() {
    let mut cpu = Cpu { a: 5, b: 3, pc: 0 };

    cpu.a = cpu.a + cpu.b;
    cpu.pc += 1;

    println!("A = {}, B = {}, PC = {}", cpu.a, cpu.b, cpu.pc);
}

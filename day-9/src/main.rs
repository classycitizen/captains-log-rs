struct Cpu {
    a: u8,
    b: u8,
}

impl Cpu {
    fn new() -> Cpu {
        Cpu { a: 0, b: 0 }
    }

    fn add_b(&mut self) {
        self.a = self.a.wrapping_add(self.b);
    }

    fn show(&self) {
        println!("A = {}, B = {}", self.a, self.b);
    }
}

fn main() {
    let mut cpu = Cpu::new();
    cpu.a = 5;
    cpu.b = 3;
    cpu.add_b();
    cpu.show();
}

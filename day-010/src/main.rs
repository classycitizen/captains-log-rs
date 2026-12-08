struct Cpu {
    a: u8,
    b: u8,
    pc: u16,
    mask: u8,
    memory: Vec<u8>,
}

impl Cpu {
    fn new(program: &[u8]) -> Cpu {
        let mut memory = program.to_vec();
        memory.resize(256, 0);
        Cpu { a: 0, b: 0, pc: 0, mask: 0, memory }
    }

    fn next_byte(&mut self) -> u8 {
        let byte = self.memory[self.pc as usize];
        self.pc += 1;
        byte
    }

    fn run(&mut self) {
        loop {
            let op = self.next_byte();
            match op {
                0x3E => self.a = self.next_byte(),
                0x06 => self.b = self.next_byte(),
                0x80 => self.a = self.a.wrapping_add(self.b),
                0x3C => self.a = self.a.wrapping_add(1),
                0x30 => self.mask = self.a,
                0x20 => self.a = self.mask,
                0xD3 => {
                    let port = self.next_byte();
                    println!("OUT port {}: {}", port, self.a);
                }
                0x76 => {
                    println!("HLT");
                    break;
                }
                _ => {
                    println!("Unknown opcode: {:#04X}", op);
                    break;
                }
            }
        }
    }
}

fn main() {
    let program = [
        0x3E, 5,
        0x06, 3,
        0x80,
        0x3C,
        0xD3, 1,
        0x30,
        0x3E, 0,
        0x20,
        0xD3, 1,
        0x76,
    ];

    let mut cpu = Cpu::new(&program);
    cpu.run();
}

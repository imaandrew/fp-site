#[derive(Clone, Copy, PartialEq)]
pub enum Inst {
    Nop,
    Run,
    Add,
    Copy,
}

pub struct Instruction {
    pub inst: Inst,
    pub size: u8,
    pub mode: u8,
}

pub struct CodeTable {
    inst1: [Inst; 256],
    size1: [u8; 256],
    mode1: [u8; 256],
    inst2: [Inst; 256],
    size2: [u8; 256],
    mode2: [u8; 256],
}

impl CodeTable {
    const fn push(a: (Inst, u8, u8), b: (Inst, u8, u8), t: &mut CodeTable, n: &mut usize) {
        let i = *n;
        (t.inst1[i], t.size1[i], t.mode1[i]) = a;
        (t.inst2[i], t.size2[i], t.mode2[i]) = b;
        *n += 1;
    }

    pub const fn new() -> Self {
        let mut t = Self {
            inst1: [Inst::Nop; 256],
            size1: [0; 256],
            mode1: [0; 256],
            inst2: [Inst::Nop; 256],
            size2: [0; 256],
            mode2: [0; 256],
        };

        const NOP: (Inst, u8, u8) = (Inst::Nop, 0, 0);
        let mut n = 0;

        Self::push((Inst::Run, 0, 0), NOP, &mut t, &mut n);

        let mut size = 0;
        while size <= 17 {
            Self::push((Inst::Add, size, 0), NOP, &mut t, &mut n);
            size += 1;
        }

        let mut mode = 0;
        while mode <= 8 {
            Self::push((Inst::Copy, 0, mode), NOP, &mut t, &mut n);
            let mut size = 4;
            while size <= 18 {
                Self::push((Inst::Copy, size, mode), NOP, &mut t, &mut n);
                size += 1;
            }
            mode += 1;
        }

        mode = 0;
        while mode <= 5 {
            let mut add = 1;
            while add <= 4 {
                let mut copy = 4;
                while copy <= 6 {
                    Self::push(
                        (Inst::Add, add, 0),
                        (Inst::Copy, copy, mode),
                        &mut t,
                        &mut n,
                    );
                    copy += 1;
                }
                add += 1;
            }
            mode += 1;
        }

        mode = 6;
        while mode <= 8 {
            let mut add = 1;
            while add <= 4 {
                Self::push((Inst::Add, add, 0), (Inst::Copy, 4, mode), &mut t, &mut n);
                add += 1;
            }
            mode += 1;
        }

        mode = 0;
        while mode <= 8 {
            Self::push((Inst::Copy, 4, mode), (Inst::Add, 1, 0), &mut t, &mut n);
            mode += 1;
        }

        t
    }

    pub const fn inst(&self, i: u8) -> (Instruction, Instruction) {
        (
            Instruction {
                inst: self.inst1[i as usize],
                size: self.size1[i as usize],
                mode: self.mode1[i as usize],
            },
            Instruction {
                inst: self.inst2[i as usize],
                size: self.size2[i as usize],
                mode: self.mode2[i as usize],
            },
        )
    }
}

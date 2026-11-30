use crate::{
    n64::{
        N64Error,
        decode::{VCD_HERE, VCD_SELF},
    },
    reader::Reader,
};

pub struct AddrCache {
    near: Vec<u32>,
    next_slot: usize,
    same: Vec<u32>,
}

impl Default for AddrCache {
    fn default() -> Self {
        Self::new(4, 3)
    }
}

impl AddrCache {
    fn new(near_len: usize, same_len: usize) -> Self {
        Self {
            near: vec![0; near_len],
            next_slot: 0,
            same: vec![0; same_len * 256],
        }
    }

    pub fn update(&mut self, addr: u32) {
        self.near[self.next_slot] = addr;
        self.next_slot = (self.next_slot + 1) % self.near.len();
        let s_same = self.same.len();
        self.same[addr as usize % s_same] = addr;
    }

    pub fn decode_addr(
        &mut self,
        here: u32,
        mode: u8,
        r: &mut Reader<'_>,
    ) -> Result<u32, N64Error> {
        let m = if mode >= 2 { mode as usize - 2 } else { 0 };

        let addr = if mode == VCD_SELF {
            r.varint()?
        } else if mode == VCD_HERE {
            let a = r.varint()?;
            here.checked_sub(a).ok_or(N64Error::InvalidAddr(a))?
        } else if mode >= 2 && m < self.near.len() {
            let a = r.varint()?;
            self.near[m]
                .checked_add(r.varint()?)
                .ok_or(N64Error::InvalidAddr(a))?
        } else {
            let m = mode as usize - (2 + self.near.len());
            self.same[m * 256 + r.u8()? as usize]
        };

        self.update(addr);

        Ok(addr)
    }
}

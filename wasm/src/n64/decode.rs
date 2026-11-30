use crate::{
    n64::{
        N64Error,
        addr_cache::AddrCache,
        code_table::{CodeTable, Inst, Instruction},
    },
    reader::Reader,
};

pub const VCD_MAGIC: [u8; 4] = [0xd6, 0xc3, 0xc4, 0x00];

pub const VCD_DECOMPRESS: u8 = 1 << 0;
pub const VCD_CODETABLE: u8 = 1 << 1;
pub const VCD_APPHEADER: u8 = 1 << 2;

pub const VCD_SOURCE: u8 = 1 << 0;
pub const VCD_TARGET: u8 = 1 << 1;
pub const XDELTA_CKSUM: u8 = 1 << 2;

pub const VCD_SELF: u8 = 0;
pub const VCD_HERE: u8 = 1;

pub fn decode(source: &[u8], delta: &[u8]) -> Result<Vec<u8>, N64Error> {
    let mut r = Reader::new(delta);

    if r.take(4)? != VCD_MAGIC {
        return Err(N64Error::InvalidHeader);
    }

    let hdr_indicator = r.u8()?;
    if hdr_indicator & VCD_DECOMPRESS != 0 {
        return Err(N64Error::NotImplemented("compression"));
    }
    if hdr_indicator & VCD_CODETABLE != 0 {
        return Err(N64Error::NotImplemented("custom code table"));
    }
    if hdr_indicator & VCD_APPHEADER != 0 {
        let len = r.varint()? as usize;
        r.take(len)?;
    }

    let mut output = vec![];

    while !r.at_end() {
        let win = r.u8()?;
        if win & (VCD_SOURCE | VCD_TARGET) == VCD_SOURCE | VCD_TARGET {
            return Err(N64Error::InvalidWinIndicator);
        }

        let s = [];
        let segment = if win & (VCD_SOURCE | VCD_TARGET) != 0 {
            let (len, pos) = (r.varint()? as usize, r.varint()? as usize);
            let seg = if win & VCD_SOURCE != 0 {
                source
            } else {
                &output[..]
            };
            seg.get(pos..)
                .and_then(|s| s.get(..len))
                .ok_or(N64Error::InvalidAddr(pos as u32))?
        } else {
            &s[..]
        };

        r.varint()?;
        let target_win_len = r.varint()? as usize;
        if r.varint()? != 0 {
            return Err(N64Error::NotImplemented("secondary compression"));
        }
        let data_len = r.varint()?;
        let inst_len = r.varint()?;
        let addr_len = r.varint()?;

        let cksum = if win & XDELTA_CKSUM != 0 {
            Some(r.u32()?)
        } else {
            None
        };

        let (mut data, mut inst, mut addrs) = (
            Reader::new(r.take(data_len as usize)?),
            Reader::new(r.take(inst_len as usize)?),
            Reader::new(r.take(addr_len as usize)?),
        );

        const TABLE: CodeTable = CodeTable::new();
        let mut out = Vec::with_capacity(target_win_len);
        let mut cache = AddrCache::default();

        let mut decode_inst = |i: Instruction, inst: &mut Reader<'_>| -> Result<(), N64Error> {
            if i.inst == Inst::Nop {
                return Ok(());
            }

            let size = if i.size == 0 {
                inst.varint()? as usize
            } else {
                i.size as usize
            };

            match i.inst {
                Inst::Nop => (),
                Inst::Run => out.resize(out.len() + size, data.u8()?),
                Inst::Add => out.extend_from_slice(data.take(size)?),
                Inst::Copy => {
                    let here = segment.len() + out.len();
                    let addr = cache.decode_addr(here as u32, i.mode, &mut addrs)? as usize;
                    if addr >= here {
                        return Err(N64Error::InvalidAddr(addr as u32));
                    }
                    if addr + size <= segment.len() {
                        out.extend_from_slice(&segment[addr..][..size]);
                    } else {
                        for k in 0..size {
                            let a = addr + k;
                            out.push(if a < segment.len() {
                                segment[a]
                            } else {
                                out[a - segment.len()]
                            });
                        }
                    }
                }
            }

            Ok(())
        };

        while !inst.at_end() {
            let (a, b) = TABLE.inst(inst.u8()?);
            decode_inst(a, &mut inst)?;
            decode_inst(b, &mut inst)?;
        }

        if !data.at_end() || !addrs.at_end() {
            return Err(N64Error::LeftoverSectionData);
        }

        if out.len() != target_win_len {
            return Err(N64Error::WindowSizeMismatch(target_win_len, out.len()));
        }

        if let Some(cksum) = cksum {
            let hash = adler32::RollingAdler32::from_buffer(&out).hash();
            if hash != cksum {
                return Err(N64Error::WindowsChecksumMismatch(cksum, hash));
            }
        }

        output.append(&mut out);
    }
    Ok(output)
}

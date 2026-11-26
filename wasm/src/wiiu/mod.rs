use crate::n64::VCDiffDecoderError;
use crate::{Region, WiiUPatcherSettings, n64_decode};
use aho_corasick::{AhoCorasick, BuildError, MatchKind};
use std::collections::HashSet;
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::str;
use tar::{Archive, Builder};
use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, result::ZipError, write::ZipWriter};

#[derive(Error, Debug)]
pub enum WiiUError {
    #[error("unknown archive format")]
    UnknownArchive,
    #[error(transparent)]
    Zip(#[from] ZipError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    InvalidStr(#[from] std::str::Utf8Error),
    #[error(transparent)]
    AhoCorasick(#[from] BuildError),
    #[error(transparent)]
    Patcher(#[from] VCDiffDecoderError),
    #[error("Invalid path: {0}")]
    InvalidPath(PathBuf),
    #[error("Invalid archive")]
    InvalidArchive,
    #[error("Archive missing files")]
    MissingFiles,
    #[error("No ROM found in archive")]
    MissingRom,
    #[error("Could not determine region")]
    AmbiguousRegion,
}

const ZIP_MAGIC: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const TAR_MAGIC: [u8; 4] = [0x75, 0x73, 0x74, 0x61];
const TAR_OFFSET: u64 = 0x101;

#[derive(PartialEq)]
enum ArchiveFormat {
    Unknown,
    Zip,
    Tar,
}

const ROMS: [(&str, Region); 2] = [("UNMQE0.785", Region::Us), ("Unmqj0.716", Region::Jp)];

fn archive_format(input: &[u8]) -> ArchiveFormat {
    let Some(magic) = input.get(..4) else {
        return ArchiveFormat::Unknown;
    };
    if magic == ZIP_MAGIC {
        return ArchiveFormat::Zip;
    }

    let Some(magic) = input.get(TAR_OFFSET as usize..TAR_OFFSET as usize + 4) else {
        return ArchiveFormat::Unknown;
    };

    if magic == TAR_MAGIC {
        return ArchiveFormat::Tar;
    }

    ArchiveFormat::Unknown
}

pub fn detect_region(input: &[u8]) -> Result<Region, WiiUError> {
    let names: Vec<String> = match archive_format(input) {
        ArchiveFormat::Zip => ZipArchive::new(Cursor::new(input))?
            .file_names()
            .map(|x| x.map(String::from))
            .collect::<Result<_, _>>()?,
        ArchiveFormat::Tar => Archive::new(Cursor::new(input))
            .entries_with_seek()?
            .map(|e| Ok(e?.path()?.to_string_lossy().into_owned()))
            .collect::<Result<_, WiiUError>>()?,
        ArchiveFormat::Unknown => return Err(WiiUError::UnknownArchive),
    };
    let found: Vec<Region> = ROMS
        .iter()
        .filter(|(rom, _)| {
            names
                .iter()
                .any(|n| Path::new(n).file_name().is_some_and(|f| f == *rom))
        })
        .map(|&(_, r)| r)
        .collect();
    match found[..] {
        [r] => Ok(r),
        [] => Err(WiiUError::MissingRom),
        _ => Err(WiiUError::AmbiguousRegion),
    }
}

fn replaced_required_files(not_replaced: &HashSet<&str>) -> bool {
    let matched = |x: &str| !not_replaced.contains(&x);

    ((matched("UNMQE0.785") && matched("UNMQE0.z64.ini"))
        || (matched("Unmqj0.716") && matched("UNMQJ0.z64.ini")))
        && matched("app.xml")
        && matched("meta.xml")
        && matched("FrameLayout.arc")
}

pub fn patch(s: &mut WiiUPatcherSettings) -> Result<Vec<u8>, WiiUError> {
    let mut replace_list: HashSet<&'static str> = HashSet::from([
        "UNMQE0.785",
        "Unmqj0.716",
        "UNMQE0.z64.ini",
        "UNMQJ0.z64.ini",
        "app.xml",
        "meta.xml",
        "FrameLayout.arc",
    ]);

    let title_id = format!(
        "000500007080{:02X}{:02X}",
        if s.region == Region::Us { b'U' } else { b'J' },
        (s.enable_dark_filter as u8) << 4 | (s.enable_widescreen as u8) << 5
    );
    let group_id = format!("0000{}", &title_id[10..14]);
    let patterns = &[
        "NACE",
        "NAEJ",
        "Paper Mario",
        "マリオストーリー",
        "0005000010199700",
        "0005000010199600",
        "00001997",
        "00001996",
    ];
    let replacements = &[
        "FPUS", "FPJP", "fp-us", "fp-jp", &title_id, &title_id, &group_id, &group_id,
    ];

    let ac = AhoCorasick::builder()
        .match_kind(MatchKind::LeftmostLongest)
        .build(patterns)?;

    let replace_file = |p: &str, d: Vec<u8>| -> Result<Vec<u8>, WiiUError> {
        match p {
            "UNMQE0.785" | "Unmqj0.716" => Ok(n64_decode(&d, &s.rom_patch)?),
            "UNMQE0.z64.ini" | "UNMQJ0.z64.ini" => Ok(std::mem::take(&mut s.config)),
            "app.xml" | "meta.xml" => Ok(ac.replace_all_bytes(&d, replacements)),
            "FrameLayout.arc" => Ok(std::mem::take(&mut s.frame_layout)),
            _ => Ok(d),
        }
    };

    let fmt = archive_format(&s.input);

    if fmt == ArchiveFormat::Unknown {
        return Err(WiiUError::UnknownArchive);
    }

    let c = Cursor::new(&s.input);

    let output = vec![];
    let f = Ok(match fmt {
        ArchiveFormat::Zip => edit_zip(c, Cursor::new(output), &mut replace_list, replace_file)?,
        ArchiveFormat::Tar => edit_tar(c, Cursor::new(output), &mut replace_list, replace_file)?,
        ArchiveFormat::Unknown => unreachable!(),
    }
    .into_inner());

    if !replaced_required_files(&replace_list) {
        return Err(WiiUError::MissingFiles);
    }

    f
}

fn edit_zip<R: Read + io::Seek, W: Write + io::Seek>(
    data: R,
    out: W,
    replace: &mut HashSet<&'static str>,
    mut edit: impl FnMut(&str, Vec<u8>) -> Result<Vec<u8>, WiiUError>,
) -> Result<W, WiiUError> {
    let mut input = ZipArchive::new(data)?;
    let mut output = ZipWriter::new(out);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    for i in 0..input.len() {
        let mut f = input.by_index(i)?;
        let path = f.enclosed_name().ok_or(WiiUError::InvalidArchive)?;
        let fname = path
            .file_name()
            .ok_or(WiiUError::InvalidPath(path.clone()))?
            .to_str()
            .ok_or(WiiUError::InvalidPath(path.clone()))?
            .to_string();
        if !replace.contains(fname.as_str()) {
            output.raw_copy_file(f)?;
            continue;
        }

        replace.remove(fname.as_str());

        let mut contents = Vec::with_capacity(f.size() as usize);
        f.read_to_end(&mut contents)?;
        output.start_file_from_path(path, options)?;
        output.write_all(&edit(&fname, contents)?)?;
    }

    Ok(output.finish()?)
}

fn edit_tar<R: Read, W: Write>(
    data: R,
    out: W,
    replace: &mut HashSet<&'static str>,
    mut edit: impl FnMut(&str, Vec<u8>) -> Result<Vec<u8>, WiiUError>,
) -> Result<W, WiiUError> {
    let mut input = Archive::new(data);
    let mut output = Builder::new(out);

    for e in input.entries()? {
        let mut e = e?;
        let path = e.path()?.to_path_buf();
        let mut header = e.header().clone();
        let fname = if let Some(p) = path.file_name() {
            p.to_str()
                .ok_or(WiiUError::InvalidPath(path.to_path_buf()))?
                .to_string()
        } else {
            output.append_data(&mut header, path, e)?;
            continue;
        };

        if !replace.contains(fname.as_str()) {
            output.append_data(&mut header, path, e)?;
            continue;
        }

        replace.remove(fname.as_str());

        let mut contents = Vec::with_capacity(e.size() as usize);
        e.read_to_end(&mut contents)?;
        let p = edit(&fname, contents)?;
        header.set_size(p.len() as u64);
        header.set_cksum();
        output.append_data(&mut header, path, &*p)?;
    }

    Ok(output.into_inner()?)
}

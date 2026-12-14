use std::{fs, path::Path};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const HASHES: usize = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Posting {
    pub track: u32,
    pub frame: u32,
}

#[derive(Debug, Deserialize)]
struct IndexMetadata {
    storage: String,
    frame_bits: u8,
    cap: u32,
    #[serde(default)]
    signature: String,
    #[serde(default)]
    binding: String,
    #[serde(default)]
    metadata_bytes: Option<u64>,
    #[serde(default)]
    metadata_sha256: Option<String>,
    #[serde(default)]
    source_bytes: Option<u64>,
}

/// Read the published Veyra `counts.npy`, `offsets.npy` and `packed.npy`
/// posting format. The arrays are memory efficient enough to retain as packed
/// words; no NumPy, Python or extension module is required.
pub struct CompactIndex {
    counts: Vec<u32>,
    offsets: Vec<u64>,
    packed: Vec<u32>,
    frame_bits: u8,
    cap: u32,
}

impl CompactIndex {
    pub fn open(
        index_file_or_directory: &Path,
        metadata_database: &Path,
        expected_signature: &str,
        expected_cap: u32,
    ) -> Result<Self> {
        let (index_path, array_base) = if index_file_or_directory.is_dir() {
            (
                index_file_or_directory.join("index.json"),
                index_file_or_directory.to_owned(),
            )
        } else if index_file_or_directory
            .file_name()
            .is_some_and(|n| n == "index.json")
        {
            (
                index_file_or_directory.to_owned(),
                index_file_or_directory
                    .parent()
                    .unwrap_or(Path::new("."))
                    .to_owned(),
            )
        } else {
            let name = index_file_or_directory
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let Some(prefix) = name.strip_suffix(".index.json") else {
                bail!("expected a Veyra posting index path or directory");
            };
            (
                index_file_or_directory.to_owned(),
                index_file_or_directory
                    .parent()
                    .unwrap_or(Path::new("."))
                    .join(prefix),
            )
        };
        let metadata: IndexMetadata = serde_json::from_slice(
            &fs::read(&index_path).with_context(|| format!("reading {}", index_path.display()))?,
        )
        .with_context(|| format!("parsing {}", index_path.display()))?;
        ensure!(
            metadata.storage == "packed32",
            "unsupported Veyra posting storage: {}",
            metadata.storage
        );
        ensure!(
            (1..=30).contains(&metadata.frame_bits),
            "invalid Veyra posting frame width"
        );
        ensure!(
            metadata.signature.is_empty() || metadata.signature == expected_signature,
            "posting index parameters differ from engine.json"
        );
        ensure!(
            metadata.cap == expected_cap,
            "posting index cap differs from engine.json"
        );
        ensure!(
            metadata.binding.is_empty()
                || metadata.binding == "metadata_sha256"
                || metadata.binding == "resource_revision",
            "unsupported Veyra posting binding"
        );
        if let Some(bytes) = metadata.metadata_bytes {
            ensure!(
                fs::metadata(metadata_database)?.len() == bytes,
                "Veyra metadata database size differs from posting index"
            );
        } else if let Some(bytes) = metadata.source_bytes {
            ensure!(
                fs::metadata(metadata_database)?.len() == bytes,
                "Veyra source database size differs from posting index"
            );
        }
        if let Some(expected) = metadata.metadata_sha256.as_deref() {
            let digest = Sha256::digest(fs::read(metadata_database)?);
            ensure!(
                format!("{digest:x}") == expected,
                "Veyra metadata database SHA-256 differs from posting index"
            );
        }

        let (counts_path, offsets_path, packed_path) = if index_file_or_directory.is_dir() {
            (
                array_base.join("counts.npy"),
                array_base.join("offsets.npy"),
                array_base.join("packed.npy"),
            )
        } else if index_file_or_directory
            .file_name()
            .is_some_and(|n| n == "index.json")
        {
            (
                array_base.join("counts.npy"),
                array_base.join("offsets.npy"),
                array_base.join("packed.npy"),
            )
        } else {
            (
                append_suffix(&array_base, ".counts.npy"),
                append_suffix(&array_base, ".offsets.npy"),
                append_suffix(&array_base, ".packed.npy"),
            )
        };
        let counts = read_npy_unsigned(&counts_path, &[2, 4])?
            .into_iter()
            .map(|value| u32::try_from(value).context("Veyra posting count exceeds u32"))
            .collect::<Result<Vec<_>>>()?;
        let offsets = read_npy_unsigned(&offsets_path, &[4, 8])?;
        let packed = read_npy_u32(&packed_path)?;
        ensure!(
            counts.len() == HASHES,
            "Veyra count array must contain {HASHES} hashes"
        );
        ensure!(
            offsets.len() == HASHES + 1,
            "Veyra offsets array must contain {} entries",
            HASHES + 1
        );
        ensure!(
            offsets[0] == 0 && offsets[HASHES] == packed.len() as u64,
            "Veyra posting offsets do not cover the packed array"
        );
        ensure!(
            offsets.windows(2).all(|w| w[0] <= w[1]),
            "Veyra posting offsets are not monotonic"
        );
        ensure!(metadata.cap > 0, "Veyra posting cap is zero");
        Ok(Self {
            counts,
            offsets,
            packed,
            frame_bits: metadata.frame_bits,
            cap: metadata.cap,
        })
    }

    pub fn postings(&self, hash: u32) -> impl Iterator<Item = Posting> + '_ {
        let h = hash as usize;
        let range = if h >= HASHES || self.counts[h] > self.cap {
            0..0
        } else {
            self.offsets[h] as usize..self.offsets[h + 1] as usize
        };
        self.packed[range].iter().copied().map(|word| Posting {
            track: word >> self.frame_bits,
            frame: word & ((1u32 << self.frame_bits) - 1),
        })
    }

    pub fn row_count(&self) -> usize {
        self.packed.len()
    }
    pub fn track_slots(&self) -> u8 {
        32 - self.frame_bits
    }
}

fn append_suffix(base: &Path, suffix: &str) -> std::path::PathBuf {
    let mut name = base.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn read_npy_u32(path: &Path) -> Result<Vec<u32>> {
    read_npy(path, "<u4", 4)?
        .chunks_exact(4)
        .map(|b| Ok(u32::from_le_bytes(b.try_into()?)))
        .collect()
}

fn read_npy_unsigned(path: &Path, allowed_widths: &[usize]) -> Result<Vec<u64>> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    ensure!(
        bytes.len() >= 10 && &bytes[..6] == b"\x93NUMPY",
        "{} is not a NumPy array",
        path.display()
    );
    let (header_len, header_start): (usize, usize) = match bytes[6] {
        1 => (u16::from_le_bytes([bytes[8], bytes[9]]) as usize, 10),
        2 | 3 if bytes.len() >= 12 => (u32::from_le_bytes(bytes[8..12].try_into()?) as usize, 12),
        major => bail!(
            "unsupported NumPy format version {major} in {}",
            path.display()
        ),
    };
    let payload_start = header_start
        .checked_add(header_len)
        .context("NumPy header length overflow")?;
    ensure!(
        payload_start <= bytes.len(),
        "truncated NumPy header in {}",
        path.display()
    );
    let header = std::str::from_utf8(&bytes[header_start..payload_start])?;
    ensure!(
        header.contains("False") && !header.contains("True"),
        "{} must not enable NumPy object data",
        path.display()
    );
    let width = if allowed_widths.contains(&2)
        && (header.contains("'<u2'") || header.contains("\"<u2\""))
    {
        2
    } else if allowed_widths.contains(&4)
        && (header.contains("'<u4'") || header.contains("\"<u4\""))
    {
        4
    } else if allowed_widths.contains(&8)
        && (header.contains("'<u8'") || header.contains("\"<u8\""))
    {
        8
    } else {
        bail!(
            "{} must use one of the supported little-endian unsigned integer widths {:?}",
            path.display(),
            allowed_widths
        )
    };
    let payload = &bytes[payload_start..];
    ensure!(
        payload.len() % width == 0,
        "{} has a partial unsigned integer",
        path.display()
    );
    Ok(payload
        .chunks_exact(width)
        .map(|chunk| match width {
            2 => u16::from_le_bytes(chunk.try_into().unwrap()) as u64,
            4 => u32::from_le_bytes(chunk.try_into().unwrap()) as u64,
            8 => u64::from_le_bytes(chunk.try_into().unwrap()),
            _ => unreachable!(),
        })
        .collect())
}

fn read_npy(path: &Path, dtype: &str, width: usize) -> Result<Vec<u8>> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    ensure!(
        bytes.len() >= 10 && &bytes[..6] == b"\x93NUMPY",
        "{} is not a NumPy array",
        path.display()
    );
    let major = bytes[6];
    let (header_len, header_start): (usize, usize) = match major {
        1 => (u16::from_le_bytes([bytes[8], bytes[9]]) as usize, 10),
        2 | 3 if bytes.len() >= 12 => (u32::from_le_bytes(bytes[8..12].try_into()?) as usize, 12),
        _ => bail!(
            "unsupported NumPy format version {major} in {}",
            path.display()
        ),
    };
    let payload_start = header_start
        .checked_add(header_len)
        .context("NumPy header length overflow")?;
    ensure!(
        payload_start <= bytes.len(),
        "truncated NumPy header in {}",
        path.display()
    );
    let header = std::str::from_utf8(&bytes[header_start..payload_start])
        .with_context(|| format!("invalid NumPy header in {}", path.display()))?;
    ensure!(
        header.contains(&format!("'{dtype}'")) || header.contains(&format!("\"{dtype}\"")),
        "{} must use little endian {dtype}",
        path.display()
    );
    ensure!(
        header.contains("False") && !header.contains("True"),
        "{} must not enable NumPy object data",
        path.display()
    );
    let payload = &bytes[payload_start..];
    ensure!(
        payload.len() % width == 0,
        "{} has a partial {dtype} value",
        path.display()
    );
    Ok(payload.to_vec())
}

//! Pure Rust restoration of Veyra's checksummed GameSub distribution packs.
//!
//! This is an installation-time operation. Runtime matching only consumes the
//! verified files published here; no Python, NumPy or native extension is used.

use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, bail, ensure};
use flate2::read::ZlibDecoder;
use ruzstd::decoding::StreamingDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const BLOCK_TRACKS: usize = 256;
const HASH_BITS: u32 = 20;
const HASHES: usize = 1 << HASH_BITS;
const PREPARE_NEEDED: &str = "prepare-needed.txt";
const PREPARE_READY: &str = "prepare-ready.txt";
const RECIPE: &str = ".distribution/recipe.json";
const MANIFEST: &str = "resources.json";
const POSTING_NAMES: [&str; 7] = [
    "track-postings.index.json",
    "track-postings.offsets.npy",
    "track-postings.packed.npy",
    "postings.index.json",
    "postings.counts.npy",
    "postings.offsets.npy",
    "postings.packed.npy",
];

#[derive(Clone, Debug, Default, Serialize)]
pub struct PreparationReport {
    pub already_ready: bool,
    pub restored_files: Vec<String>,
    pub verified_files: usize,
    pub restored_bytes: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct FileSpec {
    bytes: u64,
    sha256: String,
}

/// Restore `.distribution` outputs described by its authenticated recipe.
/// Existing outputs are accepted only when their size and SHA-256 match.
pub fn prepare_distribution(root: &Path) -> Result<PreparationReport> {
    let root = root
        .canonicalize()
        .with_context(|| format!("opening GameSub root {}", root.display()))?;
    ensure!(root.is_dir(), "GameSub root is not a directory");
    let request_path = root.join(PREPARE_NEEDED);
    let request =
        fs::read(&request_path).with_context(|| format!("reading {}", request_path.display()))?;
    ensure!(
        request.len() == 65
            && request[64] == b'\n'
            && request[..64].iter().all(u8::is_ascii_hexdigit),
        "invalid GameSub preparation marker"
    );
    let recipe_path = root.join(RECIPE);
    let recipe_bytes =
        fs::read(&recipe_path).with_context(|| format!("reading {}", recipe_path.display()))?;
    ensure!(
        sha256_bytes(&recipe_bytes).as_bytes() == &request[..64],
        "GameSub preparation recipe checksum differs"
    );
    let recipe: serde_json::Value =
        serde_json::from_slice(&recipe_bytes).context("parsing GameSub preparation recipe")?;
    ensure!(
        recipe.get("version").and_then(|v| v.as_u64()) == Some(2),
        "unsupported GameSub preparation recipe version"
    );
    ensure!(
        recipe.get("block_tracks").and_then(|v| v.as_u64()) == Some(BLOCK_TRACKS as u64),
        "unsupported GameSub posting block size"
    );

    let mut expected = BTreeMap::<String, FileSpec>::new();
    let postings = recipe
        .get("postings")
        .and_then(|v| v.as_object())
        .context("recipe postings missing")?;
    ensure!(!postings.is_empty(), "recipe has no postings distributions");
    for (prefix, entry) in postings {
        validate_relative(prefix)?;
        let blob = spec_at(entry, "blob")?;
        expected.insert(
            format!("{prefix}track-postings.packed.npy"),
            spec_at(
                entry.get("files").context("posting files missing")?,
                "track-postings.packed.npy",
            )?,
        );
        let files = entry
            .get("files")
            .and_then(|v| v.as_object())
            .context("posting files invalid")?;
        ensure!(
            POSTING_NAMES.iter().all(|name| files.contains_key(*name)),
            "incomplete GameSub postings recipe for {prefix}"
        );
        for name in POSTING_NAMES {
            expected.insert(format!("{prefix}{name}"), spec_at(&entry["files"], name)?);
        }
        let blob_name = format!("{prefix}track-postings.delta.zlib");
        ensure!(
            root.join(".distribution").join(&blob_name).is_file(),
            "missing distribution blob {}",
            blob_name
        );
        // Keep the source checksum in a private recipe-derived map.
        expected.insert(format!(".distribution/{blob_name}"), blob);
    }
    let sqlite = recipe
        .get("sqlite")
        .and_then(|v| v.as_object())
        .context("recipe sqlite map missing")?;
    for (name, entry) in sqlite {
        validate_relative(name)?;
        let out = spec_at(entry, "file")?;
        let blob = spec_at(entry, "blob")?;
        expected.insert(name.clone(), out);
        expected.insert(format!(".distribution/{name}.zst"), blob);
    }
    let zstd = recipe
        .get("zstd")
        .and_then(|v| v.as_object())
        .context("recipe zstd map missing")?;
    for (name, entry) in zstd {
        validate_relative(name)?;
        expected.insert(name.clone(), spec_at(entry, "file")?);
        expected.insert(format!(".distribution/{name}.zst"), spec_at(entry, "blob")?);
    }
    let direct = recipe
        .get("direct")
        .and_then(|v| v.as_object())
        .context("recipe direct map missing")?;
    for (name, value) in direct {
        validate_relative(name)?;
        expected.insert(name.clone(), serde_json::from_value(value.clone())?);
    }
    let manifest_spec: FileSpec = serde_json::from_value(
        recipe
            .get("manifest")
            .context("recipe manifest checksum missing")?
            .clone(),
    )?;
    expected.insert(MANIFEST.into(), manifest_spec.clone());

    let mut verified = BTreeMap::<String, bool>::new();
    let mut verified_count = 0usize;
    for (relative, spec) in &expected {
        let actual = if relative.starts_with(".distribution/") {
            root.join(relative)
        } else {
            root.join(relative)
        };
        if actual.is_file() && verify_file(&actual, spec).is_ok() {
            verified.insert(relative.clone(), true);
            verified_count += 1;
        } else if relative.starts_with(".distribution/") {
            bail!(
                "GameSub distribution input failed checksum verification: {}",
                actual.display()
            );
        }
    }
    let ready_path = root.join(PREPARE_READY);
    if ready_path.is_file() && fs::read(&ready_path).ok().as_deref() == Some(request.as_slice()) {
        ensure!(
            expected.iter().all(|(p, _)| verified.contains_key(p)),
            "prepare-ready marker exists but a prepared file is missing or changed"
        );
        return Ok(PreparationReport {
            already_ready: true,
            verified_files: verified_count,
            ..Default::default()
        });
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let scratch = root.join(format!(".prepare-{stamp:x}"));
    fs::create_dir(&scratch)
        .with_context(|| format!("creating staging directory {}", scratch.display()))?;
    let result = (|| -> Result<PreparationReport> {
        let payload = root.join(".distribution");
        for (prefix, entry) in postings {
            let name = format!("{prefix}track-postings.packed.npy");
            if verified.contains_key(&name) {
                continue;
            }
            restore_postings(&payload, &scratch, prefix, entry)?;
        }
        for (name, entry) in sqlite {
            if verified.contains_key(name) {
                continue;
            }
            restore_zstd(
                &payload.join(format!("{name}.zst")),
                &scratch.join(name),
                &spec_at(entry, "blob")?,
                &spec_at(entry, "file")?,
            )?;
        }
        for (name, entry) in zstd {
            if verified.contains_key(name) {
                continue;
            }
            restore_zstd(
                &payload.join(format!("{name}.zst")),
                &scratch.join(name),
                &spec_at(entry, "blob")?,
                &spec_at(entry, "file")?,
            )?;
        }
        let staged_manifest = scratch.join(MANIFEST);
        if !verified.contains_key(MANIFEST) {
            copy_verified(&payload.join(MANIFEST), &staged_manifest, &manifest_spec)?;
        }
        let mut restored_files = Vec::new();
        let mut restored_bytes = 0u64;
        // Validate the complete output set before publishing any new files.
        for (relative, spec) in expected
            .iter()
            .filter(|(p, _)| !p.starts_with(".distribution/") && !verified.contains_key(*p))
        {
            let staged = scratch.join(relative);
            verify_file(&staged, spec)
                .with_context(|| format!("verifying staged GameSub output {relative}"))?;
            restored_bytes = restored_bytes.saturating_add(spec.bytes);
            restored_files.push(relative.clone());
        }
        // Publish all generated files except the manifest. Every destination is
        // either absent or previously verified as byte-identical.
        for relative in &restored_files {
            if relative == MANIFEST {
                continue;
            }
            let dst = root.join(relative);
            if dst.exists() {
                verify_file(&dst, &expected[relative])?;
                continue;
            }
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::rename(scratch.join(relative), &dst)
                .with_context(|| format!("publishing {relative}"))?;
        }
        if restored_files.iter().any(|p| p == MANIFEST) {
            let dst = root.join(MANIFEST);
            if dst.exists() {
                verify_file(&dst, &manifest_spec)?;
            } else {
                fs::rename(&staged_manifest, &dst)
                    .context("publishing GameSub resources manifest")?;
            }
        }
        let marker_tmp = scratch.join(PREPARE_READY);
        fs::write(&marker_tmp, &request)?;
        if ready_path.exists() {
            fs::remove_file(&ready_path).context("removing stale GameSub ready marker")?;
        }
        fs::rename(marker_tmp, &ready_path).context("publishing GameSub ready marker")?;
        Ok(PreparationReport {
            already_ready: false,
            restored_files,
            verified_files: verified_count,
            restored_bytes,
        })
    })();
    let _ = fs::remove_dir_all(&scratch);
    result
}

fn restore_postings(
    payload: &Path,
    scratch: &Path,
    prefix: &str,
    entry: &serde_json::Value,
) -> Result<()> {
    let parent = Path::new(prefix).parent().unwrap_or(Path::new(""));
    let source_dir = payload.join(parent);
    let out_dir = scratch.join(parent);
    fs::create_dir_all(&out_dir)?;
    let source = |name: &str| {
        source_dir.join(format!(
            "{}{name}",
            Path::new(prefix)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        ))
    };
    let output = |name: &str| {
        out_dir.join(format!(
            "{}{name}",
            Path::new(prefix)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        ))
    };
    let files = entry.get("files").context("posting file specs missing")?;
    let blob = source("track-postings.delta.zlib");
    verify_file(&blob, &spec_at(entry, "blob")?)?;
    for name in [
        "track-postings.index.json",
        "track-postings.offsets.npy",
        "postings.index.json",
    ] {
        copy_verified(&source(name), &output(name), &spec_at(files, name)?)?;
    }
    let offsets = read_npy_u32(&output("track-postings.offsets.npy"))?;
    ensure!(
        offsets.len() >= 2 && offsets[0] == 0 && offsets.windows(2).all(|w| w[0] <= w[1]),
        "invalid track posting offsets for {prefix}"
    );
    let packed_path = output("track-postings.packed.npy");
    let mut packed = BufWriter::new(File::create(&packed_path)?);
    let rows = *offsets.last().unwrap_or(&0) as usize;
    write_npy_header(&mut packed, "<u4", rows)?;
    let mut input = BufReader::new(File::open(&blob)?);
    for first in (0..offsets.len() - 1).step_by(BLOCK_TRACKS) {
        let end = (first + BLOCK_TRACKS).min(offsets.len() - 1);
        let lo = offsets[first] as usize;
        let hi = offsets[end] as usize;
        let expected = (hi - lo)
            .checked_mul(4)
            .context("posting block size overflow")?;
        let mut size = [0; 4];
        input
            .read_exact(&mut size)
            .context("truncated posting block length")?;
        let size = u32::from_le_bytes(size) as usize;
        ensure!(
            size > 0 && size <= expected.saturating_add(expected / 100).saturating_add(1024),
            "invalid compressed posting block length"
        );
        let mut compressed = vec![0; size];
        input
            .read_exact(&mut compressed)
            .context("truncated compressed posting block")?;
        let decoder = ZlibDecoder::new(compressed.as_slice());
        let mut decoded = Vec::with_capacity(expected);
        decoder
            .take((expected + 1) as u64)
            .read_to_end(&mut decoded)
            .context("decoding zlib posting block")?;
        ensure!(
            decoded.len() == expected,
            "decoded posting block has unexpected length"
        );
        let mut track = first;
        let mut next_boundary = offsets.get(track + 1).copied().unwrap_or(0) as usize;
        let mut cumulative = 0u32;
        for global in lo..hi {
            while global >= next_boundary && track < end {
                track += 1;
                cumulative = 0;
                next_boundary = offsets.get(track + 1).copied().unwrap_or(0) as usize;
            }
            let i = global - lo;
            let n = hi - lo;
            let delta = u32::from_le_bytes([
                decoded[i],
                decoded[n + i],
                decoded[2 * n + i],
                decoded[3 * n + i],
            ]);
            cumulative = cumulative.wrapping_add(delta);
            packed.write_all(&cumulative.to_le_bytes())?;
        }
    }
    let mut trailing = [0; 1];
    ensure!(
        input.read(&mut trailing)? == 0,
        "trailing bytes in compressed posting stream"
    );
    packed.flush()?;
    verify_file(&packed_path, &spec_at(files, "track-postings.packed.npy")?)?;
    rebuild_candidate(
        &out_dir,
        &output("postings.index.json"),
        prefix,
        &offsets,
        files,
    )?;
    for name in [
        "track-postings.index.json",
        "track-postings.offsets.npy",
        "track-postings.packed.npy",
        "postings.index.json",
        "postings.counts.npy",
        "postings.offsets.npy",
        "postings.packed.npy",
    ] {
        verify_file(&output(name), &spec_at(files, name)?)?;
    }
    Ok(())
}

fn rebuild_candidate(
    dir: &Path,
    index_path: &Path,
    prefix: &str,
    by_track: &[u32],
    files: &serde_json::Value,
) -> Result<()> {
    let meta: serde_json::Value = serde_json::from_slice(&fs::read(index_path)?)?;
    let stem = Path::new(prefix)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let file = |name: &str| dir.join(format!("{stem}{name}"));
    let cap = meta
        .get("cap")
        .and_then(|v| v.as_u64())
        .context("candidate cap missing")? as u32;
    let bits = meta
        .get("frame_bits")
        .and_then(|v| v.as_u64())
        .context("candidate frame_bits missing")? as u32;
    ensure!(
        (1..=12).contains(&bits),
        "candidate frame_bits out of range"
    );
    let full = meta
        .get("full_postings")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let source_rows = meta
        .get("source_rows")
        .and_then(|v| v.as_u64())
        .context("candidate source_rows missing")?;
    let stored_rows = meta
        .get("stored_rows")
        .and_then(|v| v.as_u64())
        .context("candidate stored_rows missing")?;
    let packed = read_npy_u32(&file("track-postings.packed.npy"))?;
    ensure!(
        packed.len() as u64 == source_rows
            && by_track.last().copied().unwrap_or(0) as usize == packed.len(),
        "track posting row count differs from candidate index"
    );
    let mut counts = vec![0u32; HASHES];
    for value in &packed {
        counts[(value & (HASHES as u32 - 1)) as usize] = counts
            [(value & (HASHES as u32 - 1)) as usize]
            .checked_add(1)
            .context("posting hash count overflow")?;
    }
    let hot = counts.iter().map(|&n| !full && n > cap).collect::<Vec<_>>();
    let mut offsets = Vec::<u64>::with_capacity(HASHES + 1);
    offsets.push(0);
    for (i, &count) in counts.iter().enumerate() {
        offsets.push(offsets[i] + if hot[i] { 0 } else { u64::from(count) });
    }
    ensure!(
        *offsets.last().unwrap_or(&0) == stored_rows,
        "candidate stored row count differs from recipe"
    );
    ensure!(
        (by_track.len() - 2)
            .saturating_add(1)
            .next_power_of_two()
            .trailing_zeros()
            + bits
            <= 32,
        "candidate packed track/frame width overflows"
    );
    let count_spec = spec_at(files, "postings.counts.npy")?;
    let offset_spec = spec_at(files, "postings.offsets.npy")?;
    let count_width = if count_spec.bytes == 128 + (HASHES as u64) * 2 {
        2
    } else {
        4
    };
    let offset_width = if offset_spec.bytes == 128 + ((HASHES + 1) as u64) * 4 {
        4
    } else {
        8
    };
    let mut counts_file = BufWriter::new(File::create(file("postings.counts.npy"))?);
    write_npy_header(
        &mut counts_file,
        if count_width == 2 { "<u2" } else { "<u4" },
        HASHES,
    )?;
    for count in counts {
        if count_width == 2 {
            ensure!(count <= u16::MAX as u32, "count array requires u32");
            counts_file.write_all(&(count as u16).to_le_bytes())?;
        } else {
            counts_file.write_all(&count.to_le_bytes())?;
        }
    }
    counts_file.flush()?;
    let mut offsets_file = BufWriter::new(File::create(file("postings.offsets.npy"))?);
    write_npy_header(
        &mut offsets_file,
        if offset_width == 4 { "<u4" } else { "<u8" },
        HASHES + 1,
    )?;
    for value in &offsets {
        if offset_width == 4 {
            ensure!(*value <= u32::MAX as u64, "candidate offsets require u64");
            offsets_file.write_all(&(*value as u32).to_le_bytes())?;
        } else {
            offsets_file.write_all(&value.to_le_bytes())?;
        }
    }
    offsets_file.flush()?;
    let count = *offsets.last().unwrap_or(&0) as usize;
    let mut output = vec![0u32; count];
    let mut positions = offsets[..HASHES]
        .iter()
        .map(|x| *x as usize)
        .collect::<Vec<_>>();
    for (track, pair) in by_track.windows(2).enumerate() {
        for &value in &packed[pair[0] as usize..pair[1] as usize] {
            let hash = (value & (HASHES as u32 - 1)) as usize;
            if !hot[hash] {
                let frame = value >> HASH_BITS;
                ensure!(
                    frame < (1 << bits),
                    "candidate frame exceeds packed frame width"
                );
                let slot = positions[hash];
                ensure!(slot < output.len(), "candidate posting position overflow");
                output[slot] = ((track as u32) << bits) | frame;
                positions[hash] += 1;
            }
        }
    }
    ensure!(
        (0..HASHES).all(|i| positions[i] == offsets[i + 1] as usize),
        "candidate posting inversion was incomplete"
    );
    let mut packed_file = BufWriter::new(File::create(file("postings.packed.npy"))?);
    write_npy_header(&mut packed_file, "<u4", output.len())?;
    for value in output {
        packed_file.write_all(&value.to_le_bytes())?;
    }
    packed_file.flush()?;
    Ok(())
}

fn restore_zstd(
    source: &Path,
    dest: &Path,
    blob_spec: &FileSpec,
    file_spec: &FileSpec,
) -> Result<()> {
    verify_file(source, blob_spec)?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let input = BufReader::new(File::open(source)?);
    let mut decoder = StreamingDecoder::new(input).context("opening pure-Rust zstd stream")?;
    let mut output = BufWriter::new(File::create(dest)?);
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        let n = decoder
            .read(&mut buffer)
            .context("decoding zstd GameSub resource")?;
        if n == 0 {
            break;
        }
        bytes = bytes
            .checked_add(n as u64)
            .context("decompressed size overflow")?;
        ensure!(
            bytes <= file_spec.bytes,
            "decompressed resource exceeds declared size: {}",
            dest.display()
        );
        hash.update(&buffer[..n]);
        output.write_all(&buffer[..n])?;
    }
    output.flush()?;
    ensure!(
        bytes == file_spec.bytes && format!("{:x}", hash.finalize()) == file_spec.sha256,
        "decompressed resource checksum differs: {}",
        dest.display()
    );
    Ok(())
}

fn copy_verified(source: &Path, dest: &Path, spec: &FileSpec) -> Result<()> {
    verify_file(source, spec)?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut input = File::open(source)?;
    let mut output = OpenOptions::new().write(true).create_new(true).open(dest)?;
    std::io::copy(&mut input, &mut output)?;
    output.flush()?;
    verify_file(dest, spec)
}

fn verify_file(path: &Path, spec: &FileSpec) -> Result<()> {
    let meta = fs::metadata(path).with_context(|| format!("stat {}", path.display()))?;
    ensure!(
        meta.is_file() && meta.len() == spec.bytes,
        "size differs for {} (expected {})",
        path.display(),
        spec.bytes
    );
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1024 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    ensure!(
        format!("{:x}", hasher.finalize()) == spec.sha256,
        "SHA-256 differs for {}",
        path.display()
    );
    Ok(())
}

fn sha256_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn spec_at(value: &serde_json::Value, key: &str) -> Result<FileSpec> {
    Ok(serde_json::from_value(
        value
            .get(key)
            .with_context(|| format!("recipe field {key} missing"))?
            .clone(),
    )?)
}
fn validate_relative(value: &str) -> Result<()> {
    let p = Path::new(value);
    ensure!(
        !p.is_absolute()
            && p.components()
                .all(|c| matches!(c, std::path::Component::Normal(_))),
        "unsafe path in GameSub recipe: {value}"
    );
    Ok(())
}

fn read_npy_u32(path: &Path) -> Result<Vec<u32>> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    ensure!(
        bytes.len() >= 10 && &bytes[..6] == b"\x93NUMPY",
        "{} is not an NPY file",
        path.display()
    );
    let (header_len, start): (usize, usize) = match bytes[6] {
        1 => (u16::from_le_bytes([bytes[8], bytes[9]]) as usize, 10),
        2 | 3 if bytes.len() >= 12 => (u32::from_le_bytes(bytes[8..12].try_into()?) as usize, 12),
        v => bail!("unsupported NPY version {v}"),
    };
    let payload = start
        .checked_add(header_len)
        .context("NPY header overflow")?;
    ensure!(payload <= bytes.len(), "truncated NPY header");
    let header = std::str::from_utf8(&bytes[start..payload])?;
    ensure!(
        header.contains("'<u4'") || header.contains("\"<u4\""),
        "{} must contain little-endian u32",
        path.display()
    );
    ensure!(
        header.contains("False") && !header.contains("True"),
        "object NPY arrays are refused"
    );
    let data = &bytes[payload..];
    ensure!(data.len() % 4 == 0, "unaligned u32 NPY payload");
    Ok(data
        .chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
        .collect())
}

fn write_npy_header(out: &mut impl Write, dtype: &str, len: usize) -> Result<()> {
    let mut header = format!("{{'descr': '{dtype}', 'fortran_order': False, 'shape': ({len},), }}");
    // NPY v1 requires the preamble + header to align to 16 bytes, including newline.
    let pad = (64 - ((10 + header.len() + 1) % 64)) % 64;
    header.extend(std::iter::repeat_n(' ', pad));
    header.push('\n');
    ensure!(header.len() <= u16::MAX as usize, "NPY v1 header too long");
    out.write_all(b"\x93NUMPY\x01\x00")?;
    out.write_all(&(header.len() as u16).to_le_bytes())?;
    out.write_all(header.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn npy_header_roundtrips() {
        let mut b = Vec::new();
        write_npy_header(&mut b, "<u4", 3).unwrap();
        for x in [1u32, 7, 0xfeed] {
            b.extend_from_slice(&x.to_le_bytes());
        }
        let p = std::env::temp_dir().join(format!("larp-npy-{}.npy", std::process::id()));
        fs::write(&p, b).unwrap();
        assert_eq!(read_npy_u32(&p).unwrap(), [1, 7, 0xfeed]);
        let _ = fs::remove_file(p);
    }
}

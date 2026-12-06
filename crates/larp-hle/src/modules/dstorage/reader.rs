//! Positional reads for DirectStorage's shared source files.

use std::fs::File;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::Foundation::{ERROR_HANDLE_EOF, ERROR_IO_PENDING};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_OVERLAPPED, ReadFile};
use windows_sys::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::CreateEventW;

pub(super) const OPEN_FLAGS: u32 = FILE_FLAG_OVERLAPPED;

thread_local! {
    // One request at a time per storage worker. A private event matters:
    // waiting on the shared file handle can wake for another worker's I/O.
    static EVENT: std::cell::RefCell<Option<OwnedHandle>> = const { std::cell::RefCell::new(None) };
}

/// The file must have been opened with `OPEN_FLAGS`. Waits for this read
/// alone, leaving other workers free to read the same archive concurrently.
/// Do not use std's synchronous FileExt APIs on this overlapped handle.
fn read_at(file: &File, out: &mut [u8], offset: u64) -> io::Result<usize> {
    EVENT.with(|cell| {
        let mut event = cell.borrow_mut();
        if event.is_none() {
            // SAFETY: unnamed manual-reset event, owned by this worker.
            let handle = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            *event = Some(unsafe { OwnedHandle::from_raw_handle(handle) });
        }
        let mut overlap = OVERLAPPED::default();
        overlap.hEvent = event.as_ref().unwrap().as_raw_handle();
        overlap.Anonymous.Anonymous.Offset = offset as u32;
        overlap.Anonymous.Anonymous.OffsetHigh = (offset >> 32) as u32;
        let mut read = 0;
        // SAFETY: the buffer, OVERLAPPED, file and private event all remain
        // alive until GetOverlappedResult has finished this operation. No
        // timeout or early return is allowed while it is pending.
        let ok = unsafe {
            ReadFile(
                file.as_raw_handle(),
                out.as_mut_ptr(),
                out.len().min(u32::MAX as usize) as u32,
                &mut read,
                &mut overlap,
            )
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            match error.raw_os_error().map(|e| e as u32) {
                Some(ERROR_HANDLE_EOF) => return Ok(0),
                Some(ERROR_IO_PENDING) => {
                    if unsafe { GetOverlappedResult(file.as_raw_handle(), &overlap, &mut read, 1) }
                        == 0
                    {
                        let error = io::Error::last_os_error();
                        if error.raw_os_error() == Some(ERROR_HANDLE_EOF as i32) {
                            return Ok(0);
                        }
                        return Err(error);
                    }
                }
                _ => return Err(error),
            }
        }
        Ok(read as usize)
    })
}

pub(super) fn read_exact_at(file: &File, mut out: &mut [u8], mut offset: u64) -> io::Result<()> {
    while !out.is_empty() {
        match read_at(file, out, offset) {
            Ok(0) => return Err(io::Error::from_raw_os_error(38)),
            Ok(n) => {
                out = &mut out[n..];
                offset += n as u64;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::FileExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::sync::{Arc, Barrier};
    use std::time::Instant;

    struct Fixture(std::path::PathBuf);

    impl Fixture {
        fn new() -> (Self, Vec<u8>) {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("zlarp-storage-{}-{id}.bin", std::process::id()));
            let bytes: Vec<u8> = (0..(1 << 20))
                .map(|i| ((i * 13 + i / 251) % 256) as u8)
                .collect();
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .unwrap();
            file.write_all(&bytes).unwrap();
            (Self(path), bytes)
        }

        fn open(&self) -> File {
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(OPEN_FLAGS)
                .open(&self.0)
                .unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn concurrent_reads_of_one_archive_return_the_requested_bytes() {
        let (fixture, bytes) = Fixture::new();
        let file = fixture.open();
        let gate = Barrier::new(8);
        std::thread::scope(|scope| {
            for worker in 0..8 {
                let (file, bytes, gate) = (&file, &bytes, &gate);
                scope.spawn(move || {
                    gate.wait();
                    for round in 0..64 {
                        let offset = (worker * 7507 + round * 7919) % (bytes.len() - 4096);
                        let mut out = vec![0; 4096];
                        read_exact_at(file, &mut out, offset as u64).unwrap();
                        assert_eq!(out, bytes[offset..offset + out.len()]);
                    }
                });
            }
        });
    }

    #[test]
    fn eof_short_reads_empty_requests_and_high_offsets_are_preserved() {
        let (fixture, bytes) = Fixture::new();
        let file = fixture.open();
        read_exact_at(&file, &mut [], u64::MAX).unwrap();
        let mut tail = [0; 16];
        read_exact_at(&file, &mut tail, bytes.len() as u64 - 16).unwrap();
        assert_eq!(&tail, &bytes[bytes.len() - 16..]);
        for offset in [bytes.len() as u64, bytes.len() as u64 - 8, (1u64 << 32) + 7] {
            let error = read_exact_at(&file, &mut tail, offset).unwrap_err();
            assert_eq!(error.raw_os_error(), Some(ERROR_HANDLE_EOF as i32));
        }
        // A failed read must leave the worker's reusable event ready for
        // the next request, including a request against a different file.
        let other = fixture.open();
        read_exact_at(&other, &mut tail, 7).unwrap();
        assert_eq!(&tail, &bytes[7..23]);
    }

    #[test]
    #[ignore = "read-only throughput measurement; set LARP_DSTORAGE_BENCH_FILE to an existing large file"]
    fn streaming_read_benchmark() {
        let path = std::env::var_os("LARP_DSTORAGE_BENCH_FILE").expect("benchmark source file");
        const WORKERS: usize = 8;
        const READS: usize = 64;
        const BYTES: usize = 1 << 20;
        // Each worker reads its own region of the same file object, as the
        // storage pool does when driving through a large resource archive.
        for flags in [0u32, OPEN_FLAGS] {
            let file = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(flags)
                .open(&path)
                .unwrap();
            let reader = |file: &File, out: &mut [u8], offset: u64| {
                if flags == OPEN_FLAGS {
                    return read_exact_at(file, out, offset);
                }
                let mut done = 0;
                while done < out.len() {
                    let n = file.seek_read(&mut out[done..], offset + done as u64)?;
                    if n == 0 {
                        return Err(io::Error::from_raw_os_error(38));
                    }
                    done += n;
                }
                Ok(())
            };
            assert!(file.metadata().unwrap().len() >= (WORKERS * READS * BYTES) as u64);
            let mut warm = vec![0; BYTES];
            for i in 0..WORKERS * READS {
                reader(&file, &mut warm, (i * BYTES) as u64).unwrap();
            }
            for run in 0..3 {
                let gate = Arc::new(Barrier::new(WORKERS));
                let (elapsed, mut latency) = std::thread::scope(|scope| {
                    let joins: Vec<_> = (0..WORKERS)
                        .map(|worker| {
                            let (file, gate) = (&file, gate.clone());
                            scope.spawn(move || {
                                let mut out = vec![0; BYTES];
                                let mut times = Vec::new();
                                gate.wait();
                                let began = Instant::now();
                                for i in 0..READS {
                                    let at = Instant::now();
                                    reader(file, &mut out, ((worker * READS + i) * BYTES) as u64)
                                        .unwrap();
                                    times.push(at.elapsed().as_micros());
                                    std::hint::black_box(&out);
                                }
                                (began.elapsed(), times)
                            })
                        })
                        .collect();
                    let mut elapsed = std::time::Duration::ZERO;
                    let mut times = Vec::new();
                    for join in joins {
                        let (took, mut latency) = join.join().unwrap();
                        elapsed = elapsed.max(took);
                        times.append(&mut latency);
                    }
                    (elapsed, times)
                });
                latency.sort_unstable();
                eprintln!(
                    "storage read benchmark flags={flags:#x} run={run}: {:.1} MiB/s, median={} us p99={} us worst={} us",
                    (WORKERS * READS) as f64 / elapsed.as_secs_f64(),
                    latency[latency.len() / 2],
                    latency[latency.len() * 99 / 100],
                    latency.last().unwrap()
                );
            }
        }
    }
}

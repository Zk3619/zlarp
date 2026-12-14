//! Minimal read-only SQLite b-tree reader for the published Veyra tables.
//! It intentionally implements only standard rowid tables and SQLite's
//! documented on-disk record format; it has no SQLite C API or FFI.

use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

use anyhow::{Context, Result, bail, ensure};

#[derive(Clone, Debug)]
pub(crate) enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    #[allow(dead_code)]
    Blob(Vec<u8>),
}

pub(crate) struct Database {
    file: File,
    page_size: usize,
    usable: usize,
    page_count: u32,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        let mut file =
            File::open(path).with_context(|| format!("opening SQLite {}", path.display()))?;
        let mut header = [0u8; 100];
        file.read_exact(&mut header)
            .with_context(|| format!("reading SQLite header {}", path.display()))?;
        ensure!(
            &header[..16] == b"SQLite format 3\0",
            "{} is not a SQLite 3 database",
            path.display()
        );
        let declared = u16::from_be_bytes([header[16], header[17]]);
        let page_size = if declared == 1 {
            65_536
        } else {
            declared as usize
        };
        ensure!(
            page_size >= 512 && page_size.is_power_of_two(),
            "invalid SQLite page size in {}",
            path.display()
        );
        let reserved = usize::from(header[20]);
        ensure!(
            reserved < page_size && page_size - reserved >= 480,
            "invalid SQLite reserved-byte count"
        );
        let len = file.metadata()?.len();
        let page_count =
            u32::try_from(len / page_size as u64).context("SQLite file has too many pages")?;
        ensure!(
            u64::from(page_count) * page_size as u64 == len,
            "SQLite file ends in a partial page"
        );
        Ok(Self {
            file,
            page_size,
            usable: page_size - reserved,
            page_count,
        })
    }

    pub fn table(&mut self, name: &str) -> Result<Vec<Vec<Value>>> {
        let schema = self.read_btree(1)?;
        let mut root = None;
        for row in schema {
            if row.len() < 6 {
                continue;
            }
            if text(&row[1]) == Some("table") && text(&row[2]) == Some(name) {
                root = integer(&row[4]).and_then(|n| u32::try_from(n).ok());
                break;
            }
        }
        let root = root.with_context(|| format!("SQLite table '{name}' is missing"))?;
        self.read_btree(root)
    }

    /// Look up one row through SQLite's unique B-tree index for a text
    /// primary key. This keeps the multi-gigabyte police annotation database
    /// on disk and reads only the pages needed for the active dispatch clip.
    pub fn row_by_text_key(
        &mut self,
        table_name: &str,
        key_column: &str,
        key: &str,
    ) -> Result<Option<Vec<Value>>> {
        let schema = self.read_btree(1)?;
        let mut table_root = None;
        let mut index_root = None;
        for row in schema {
            if row.len() < 6 {
                continue;
            }
            let kind = text(&row[1]);
            let name = text(&row[2]);
            let owner = text(&row[3]);
            let root = integer(&row[4]).and_then(|n| u32::try_from(n).ok());
            if kind == Some("table") && name == Some(table_name) {
                table_root = root;
            } else if kind == Some("index")
                && owner == Some(table_name)
                && name.is_some_and(|name| {
                    name.starts_with(&format!("sqlite_autoindex_{table_name}_"))
                })
            {
                index_root = root;
            }
        }
        let (Some(table_root), Some(index_root)) = (table_root, index_root) else {
            bail!("SQLite primary-key index for {table_name}.{key_column} is missing");
        };
        let Some(rowid) = self.lookup_index_rowid(index_root, key)? else {
            return Ok(None);
        };
        self.lookup_rowid(table_root, rowid)
    }

    fn lookup_index_rowid(&mut self, mut page_no: u32, key: &str) -> Result<Option<i64>> {
        let mut visited = std::collections::HashSet::new();
        loop {
            ensure!(visited.insert(page_no), "SQLite index b-tree has a cycle");
            let page = self.read_page(page_no)?;
            let base = if page_no == 1 { 100 } else { 0 };
            ensure!(base + 12 <= self.usable, "truncated SQLite index page");
            let kind = page[base];
            ensure!(
                kind == 0x02 || kind == 0x0a,
                "SQLite primary-key index has invalid page type"
            );
            let interior = kind == 0x02;
            let count = u16::from_be_bytes([page[base + 3], page[base + 4]]) as usize;
            let header = if interior { 12 } else { 8 };
            ensure!(
                base + header + count * 2 <= self.usable,
                "SQLite index pointers exceed page"
            );
            let mut next_child = None;
            for i in 0..count {
                let ptr_at = base + header + i * 2;
                let cell = u16::from_be_bytes([page[ptr_at], page[ptr_at + 1]]) as usize;
                let child = if interior {
                    ensure!(cell + 4 <= self.usable, "truncated SQLite index cell");
                    Some(u32::from_be_bytes(page[cell..cell + 4].try_into()?))
                } else {
                    None
                };
                let key_at = cell + usize::from(interior) * 4;
                let (payload_len, size_len) = varint(&page[key_at..self.usable])?;
                let payload_len =
                    usize::try_from(payload_len).context("SQLite index key too large")?;
                let payload = self.read_payload(&page, key_at + size_len, payload_len)?;
                let values = decode_record(&payload)?;
                let Some(Value::Text(index_key)) = values.first() else {
                    bail!("SQLite index key is not text");
                };
                match index_key.as_str().cmp(key) {
                    std::cmp::Ordering::Equal => {
                        let rowid = values
                            .iter()
                            .rev()
                            .find_map(integer)
                            .context("SQLite primary-key index does not contain a rowid")?;
                        return Ok(Some(rowid));
                    }
                    std::cmp::Ordering::Greater => {
                        if interior {
                            next_child = child;
                        }
                        break;
                    }
                    std::cmp::Ordering::Less => {
                        if !interior && i + 1 == count {
                            return Ok(None);
                        }
                    }
                }
            }
            if interior {
                page_no = next_child.unwrap_or_else(|| {
                    u32::from_be_bytes(page[base + 8..base + 12].try_into().unwrap())
                });
            } else {
                return Ok(None);
            }
        }
    }

    fn lookup_rowid(&mut self, mut page_no: u32, target: i64) -> Result<Option<Vec<Value>>> {
        let mut visited = std::collections::HashSet::new();
        loop {
            ensure!(visited.insert(page_no), "SQLite table b-tree has a cycle");
            let page = self.read_page(page_no)?;
            let base = if page_no == 1 { 100 } else { 0 };
            ensure!(base + 8 <= self.usable, "truncated SQLite table page");
            let kind = page[base];
            let count = u16::from_be_bytes([page[base + 3], page[base + 4]]) as usize;
            if kind == 0x0d {
                for i in 0..count {
                    let at = base + 8 + i * 2;
                    let cell = u16::from_be_bytes([page[at], page[at + 1]]) as usize;
                    let (rowid, payload) = self.leaf_payload(&page, cell)?;
                    if rowid == target {
                        let mut row = vec![Value::Integer(rowid)];
                        row.extend(decode_record(&payload)?);
                        return Ok(Some(row));
                    }
                }
                return Ok(None);
            }
            ensure!(kind == 0x05, "SQLite rowid table has invalid page type");
            let mut next_child = None;
            for i in 0..count {
                let at = base + 12 + i * 2;
                let cell = u16::from_be_bytes([page[at], page[at + 1]]) as usize;
                ensure!(
                    cell + 4 <= self.usable,
                    "truncated SQLite table interior cell"
                );
                let child = u32::from_be_bytes(page[cell..cell + 4].try_into()?);
                let (rowid, _) = varint(&page[cell + 4..self.usable])?;
                if target <= i64::try_from(rowid).context("SQLite rowid overflow")? {
                    next_child = Some(child);
                    break;
                }
            }
            page_no = next_child.unwrap_or_else(|| {
                u32::from_be_bytes(page[base + 8..base + 12].try_into().unwrap())
            });
        }
    }

    fn read_payload(&mut self, page: &[u8], start: usize, payload_len: usize) -> Result<Vec<u8>> {
        let local_max = self.usable - 35;
        let local_min = ((self.usable - 12) * 32 / 255).saturating_sub(23);
        let local = if payload_len <= local_max {
            payload_len
        } else {
            let candidate = local_min + (payload_len - local_min) % (self.usable - 4);
            if candidate <= local_max {
                candidate
            } else {
                local_min
            }
        };
        ensure!(
            start + local <= self.usable,
            "SQLite index payload exceeds page"
        );
        let mut payload = page[start..start + local].to_vec();
        if local < payload_len {
            ensure!(
                start + local + 4 <= self.usable,
                "SQLite overflow pointer exceeds page"
            );
            let mut next = u32::from_be_bytes(page[start + local..start + local + 4].try_into()?);
            let mut remaining = payload_len - local;
            let mut visited = std::collections::HashSet::new();
            while remaining > 0 {
                ensure!(
                    visited.insert(next),
                    "SQLite overflow chain cycles at page {next}"
                );
                let overflow = self.read_page(next)?;
                let following = u32::from_be_bytes(overflow[..4].try_into()?);
                let take = remaining.min(self.usable - 4);
                payload.extend_from_slice(&overflow[4..4 + take]);
                remaining -= take;
                next = following;
                ensure!(
                    remaining == 0 || next != 0,
                    "SQLite overflow chain ends early"
                );
            }
        }
        ensure!(
            payload.len() == payload_len,
            "SQLite payload length mismatch"
        );
        Ok(payload)
    }

    fn read_page(&mut self, page_no: u32) -> Result<Vec<u8>> {
        ensure!(
            page_no > 0 && page_no <= self.page_count,
            "SQLite b-tree references out-of-range page {page_no}"
        );
        self.file.seek(SeekFrom::Start(
            u64::from(page_no - 1) * self.page_size as u64,
        ))?;
        let mut page = vec![0; self.page_size];
        self.file.read_exact(&mut page)?;
        Ok(page)
    }

    fn read_btree(&mut self, root: u32) -> Result<Vec<Vec<Value>>> {
        let mut output = Vec::new();
        let mut stack = vec![root];
        let mut visited = std::collections::HashSet::new();
        while let Some(page_no) = stack.pop() {
            ensure!(
                visited.insert(page_no),
                "SQLite b-tree has a cycle at page {page_no}"
            );
            let page = self.read_page(page_no)?;
            let base = if page_no == 1 { 100 } else { 0 };
            ensure!(
                base + 8 <= self.usable,
                "truncated SQLite b-tree page header"
            );
            match page[base] {
                0x0d => {
                    let count = u16::from_be_bytes([page[base + 3], page[base + 4]]) as usize;
                    let header_size = 8usize;
                    ensure!(
                        base + header_size + count * 2 <= self.usable,
                        "SQLite cell pointer array exceeds page"
                    );
                    let mut records = Vec::with_capacity(count);
                    for i in 0..count {
                        let ptr = u16::from_be_bytes([
                            page[base + header_size + i * 2],
                            page[base + header_size + i * 2 + 1],
                        ]) as usize;
                        ensure!(ptr < self.usable, "SQLite cell offset exceeds page");
                        let (rowid, payload) = self.leaf_payload(&page, ptr)?;
                        let mut row = vec![Value::Integer(rowid)];
                        row.extend(decode_record(&payload)?);
                        records.push(row);
                    }
                    output.extend(records);
                }
                0x05 => {
                    let count = u16::from_be_bytes([page[base + 3], page[base + 4]]) as usize;
                    ensure!(
                        base + 12 + count * 2 <= self.usable,
                        "SQLite interior cell pointer array exceeds page"
                    );
                    let right = u32::from_be_bytes(page[base + 8..base + 12].try_into()?);
                    stack.push(right);
                    // Stack is LIFO. Push cells in reverse so rows are in key order.
                    let mut children = Vec::with_capacity(count);
                    for i in 0..count {
                        let ptr =
                            u16::from_be_bytes([page[base + 12 + i * 2], page[base + 13 + i * 2]])
                                as usize;
                        ensure!(ptr + 4 <= self.usable, "truncated SQLite interior cell");
                        children.push(u32::from_be_bytes(page[ptr..ptr + 4].try_into()?));
                    }
                    for child in children.into_iter().rev() {
                        stack.push(child);
                    }
                }
                kind => bail!("SQLite page {page_no} has unsupported b-tree type 0x{kind:02x}"),
            }
        }
        Ok(output)
    }

    fn leaf_payload(&mut self, page: &[u8], cell: usize) -> Result<(i64, Vec<u8>)> {
        let (payload_len, used) = varint(&page[cell..self.usable])?;
        let (rowid, rowid_len) = varint(&page[cell + used..self.usable])?;
        let rowid = i64::try_from(rowid).context("SQLite rowid exceeds signed range")?;
        let payload_len = usize::try_from(payload_len).context("SQLite payload too large")?;
        let local_max = self.usable - 35;
        let local_min = ((self.usable - 12) * 32 / 255).saturating_sub(23);
        let local = if payload_len <= local_max {
            payload_len
        } else {
            let candidate = local_min + (payload_len - local_min) % (self.usable - 4);
            if candidate <= local_max {
                candidate
            } else {
                local_min
            }
        };
        let start = cell
            .checked_add(used + rowid_len)
            .context("SQLite cell offset overflow")?;
        ensure!(
            start + local <= self.usable,
            "SQLite local payload exceeds page"
        );
        let mut payload = page[start..start + local].to_vec();
        if local < payload_len {
            ensure!(
                start + local + 4 <= self.usable,
                "SQLite overflow pointer exceeds page"
            );
            let mut next = u32::from_be_bytes(page[start + local..start + local + 4].try_into()?);
            let mut remaining = payload_len - local;
            let mut visited = std::collections::HashSet::new();
            while remaining > 0 {
                ensure!(
                    visited.insert(next),
                    "SQLite overflow chain cycles at page {next}"
                );
                let overflow = self.read_page(next)?;
                let following = u32::from_be_bytes(overflow[..4].try_into()?);
                let take = remaining.min(self.usable - 4);
                payload.extend_from_slice(&overflow[4..4 + take]);
                remaining -= take;
                next = following;
                ensure!(
                    remaining == 0 || next != 0,
                    "SQLite overflow chain ends early"
                );
            }
        }
        ensure!(
            payload.len() == payload_len,
            "SQLite payload length mismatch"
        );
        Ok((rowid, payload))
    }
}

fn decode_record(payload: &[u8]) -> Result<Vec<Value>> {
    let (header_len, consumed) = varint(payload)?;
    let header_len = usize::try_from(header_len).context("SQLite record header is too large")?;
    ensure!(
        header_len >= consumed && header_len <= payload.len(),
        "invalid SQLite record header size"
    );
    let mut serials = Vec::new();
    let mut cursor = consumed;
    while cursor < header_len {
        let (serial, size) = varint(&payload[cursor..header_len])?;
        serials.push(serial);
        cursor += size;
    }
    ensure!(
        cursor == header_len,
        "SQLite record header has a partial serial type"
    );
    let mut data = header_len;
    let mut values = Vec::with_capacity(serials.len());
    for serial in serials {
        let (size, value) = match serial {
            0 => (0, Value::Null),
            1 => (1, Value::Integer(read_signed(&payload[data..], 1)?)),
            2 => (2, Value::Integer(read_signed(&payload[data..], 2)?)),
            3 => (3, Value::Integer(read_signed(&payload[data..], 3)?)),
            4 => (4, Value::Integer(read_signed(&payload[data..], 4)?)),
            5 => (6, Value::Integer(read_signed(&payload[data..], 6)?)),
            6 => (8, Value::Integer(read_signed(&payload[data..], 8)?)),
            7 => {
                ensure!(data + 8 <= payload.len(), "truncated SQLite real value");
                (
                    8,
                    Value::Real(f64::from_bits(u64::from_be_bytes(
                        payload[data..data + 8].try_into()?,
                    ))),
                )
            }
            8 => (0, Value::Integer(0)),
            9 => (0, Value::Integer(1)),
            10 | 11 => bail!("reserved SQLite serial type {serial}"),
            n if n % 2 == 0 => {
                let size = usize::try_from((n - 12) / 2).context("SQLite blob is too large")?;
                ensure!(data + size <= payload.len(), "truncated SQLite blob");
                (size, Value::Blob(payload[data..data + size].to_vec()))
            }
            n => {
                let size = usize::try_from((n - 13) / 2).context("SQLite text is too large")?;
                ensure!(data + size <= payload.len(), "truncated SQLite text");
                let text = std::str::from_utf8(&payload[data..data + size])?.to_owned();
                (size, Value::Text(text))
            }
        };
        data = data
            .checked_add(size)
            .context("SQLite record size overflow")?;
        values.push(value);
    }
    ensure!(data <= payload.len(), "SQLite record data exceeds payload");
    Ok(values)
}

fn read_signed(bytes: &[u8], size: usize) -> Result<i64> {
    ensure!(bytes.len() >= size, "truncated SQLite integer");
    let mut value = 0i64;
    for byte in &bytes[..size] {
        value = (value << 8) | i64::from(*byte);
    }
    let shift = 64usize - size * 8;
    Ok((value << shift) >> shift)
}

fn varint(bytes: &[u8]) -> Result<(u64, usize)> {
    let mut value = 0u64;
    for i in 0..9 {
        ensure!(i < bytes.len(), "truncated SQLite varint");
        let byte = bytes[i];
        if i == 8 {
            return Ok(((value << 8) | u64::from(byte), 9));
        }
        value = (value << 7) | u64::from(byte & 0x7f);
        if byte & 0x80 == 0 {
            return Ok((value, i + 1));
        }
    }
    unreachable!()
}

pub(crate) fn text(value: &Value) -> Option<&str> {
    if let Value::Text(v) = value {
        Some(v)
    } else {
        None
    }
}
pub(crate) fn integer(value: &Value) -> Option<i64> {
    if let Value::Integer(v) = value {
        Some(*v)
    } else {
        None
    }
}
pub(crate) fn blob(value: &Value) -> Option<&[u8]> {
    if let Value::Blob(v) = value {
        Some(v)
    } else {
        None
    }
}
pub(crate) fn real(value: &Value) -> Option<f64> {
    match value {
        Value::Real(v) => Some(*v),
        Value::Integer(v) => Some(*v as f64),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_integer_text_null_and_float_records() {
        // Header contains four serial types: NULL, one-byte integer, one-byte
        // UTF-8 text and an eight-byte IEEE-754 value.
        let payload = [5, 0, 1, 15, 7, 42, b'x', 0x3f, 0xf0, 0, 0, 0, 0, 0, 0];
        let row = decode_record(&payload).unwrap();
        assert!(matches!(row[0], Value::Null));
        assert_eq!(integer(&row[1]), Some(42));
        assert_eq!(text(&row[2]), Some("x"));
        assert_eq!(real(&row[3]), Some(1.0));
    }

    #[test]
    fn decodes_nine_byte_sqlite_varint() {
        let bytes = [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
        assert_eq!(varint(&bytes).unwrap(), (u64::MAX, 9));
    }
}

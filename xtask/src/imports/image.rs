//! Reads the names of the libraries a Windows program imports, from the
//! bytes of its file.

/// Index of the import table in the data directories.
const IMPORTS: usize = 1;
/// Index of the delay-load import table in the data directories.
const DELAYED_IMPORTS: usize = 13;

/// The libraries the program in `bytes` imports, including the ones it
/// loads on first use, in the order the file lists them. `None` when
/// `bytes` is not a Windows program or its tables cannot be followed.
pub fn imported_libraries(bytes: &[u8]) -> Option<Vec<String>> {
    let image = Image::parse(bytes)?;
    // Each entry is (table, entry size, offset of the name in an entry).
    let tables = [(IMPORTS, 20, 12), (DELAYED_IMPORTS, 32, 4)];
    let mut libraries = Vec::new();
    for (table, entry_size, name_at) in tables {
        let Some(mut entry) = image.directory(table) else {
            continue;
        };
        loop {
            let fields = bytes.get(entry..entry.checked_add(entry_size)?)?;
            if fields.iter().all(|byte| *byte == 0) {
                break;
            }
            let name = image.offset(u32_at(bytes, entry + name_at)?)?;
            libraries.push(text_at(bytes, name)?);
            entry += entry_size;
        }
    }
    Some(libraries)
}

/// The parts of a program's headers needed to find its tables.
struct Image<'a> {
    bytes: &'a [u8],
    /// Offset of the data directories.
    directories: usize,
    /// Offset of the section table and how many sections it has.
    sections: usize,
    section_count: usize,
}

impl<'a> Image<'a> {
    fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.get(..2)? != b"MZ" {
            return None;
        }
        let header = usize::try_from(u32_at(bytes, 0x3C)?).ok()?;
        if bytes.get(header..header.checked_add(4)?)? != b"PE\0\0" {
            return None;
        }
        let section_count = usize::from(u16_at(bytes, header + 6)?);
        let optional_size = usize::from(u16_at(bytes, header + 20)?);
        let optional = header + 24;
        // The directories sit after fields whose size depends on whether
        // the program is 64-bit.
        let directories = match u16_at(bytes, optional)? {
            0x20B => optional + 112,
            0x10B => optional + 96,
            _ => return None,
        };
        Some(Self {
            bytes,
            directories,
            sections: optional + optional_size,
            section_count,
        })
    }

    /// The file offset of data directory `index`, or `None` when the
    /// program has no such table.
    fn directory(&self, index: usize) -> Option<usize> {
        let address = u32_at(self.bytes, self.directories + index * 8)?;
        if address == 0 {
            return None;
        }
        self.offset(address)
    }

    /// Where in the file the in-memory address `address` is stored.
    fn offset(&self, address: u32) -> Option<usize> {
        (0..self.section_count).find_map(|index| {
            let section = self.sections + index * 40;
            let virtual_size = u32_at(self.bytes, section + 8)?;
            let start = u32_at(self.bytes, section + 12)?;
            let raw_size = u32_at(self.bytes, section + 16)?;
            let raw_start = u32_at(self.bytes, section + 20)?;
            let end = start.checked_add(virtual_size.max(raw_size))?;
            if !(start..end).contains(&address) {
                return None;
            }
            usize::try_from(address - start + raw_start).ok()
        })
    }
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let field = bytes.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes(field.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let field = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(field.try_into().ok()?))
}

/// The NUL-terminated text that starts at `at`.
fn text_at(bytes: &[u8], at: usize) -> Option<String> {
    let rest = bytes.get(at..)?;
    let end = rest.iter().position(|byte| *byte == 0)?;
    String::from_utf8(rest[..end].to_vec()).ok()
}

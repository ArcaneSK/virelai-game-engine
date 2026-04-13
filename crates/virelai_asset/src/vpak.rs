use serde::{Deserialize, Serialize};
use std::io::{BufWriter, Seek, SeekFrom, Write};

/// Magic bytes at the start of every .vpak file.
const VPAK_MAGIC: &[u8; 4] = b"VPAK";
/// Current format version.
const VPAK_VERSION: u32 = 1;
/// Header size: 4 (magic) + 4 (version) + 4 (entry count) + 8 (manifest offset) = 20 bytes.
const HEADER_SIZE: u64 = 20;

/// Describes a single file stored inside a .vpak archive.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VpakEntry {
    pub path: String,
    pub offset: u64,
    pub size: u64,
    pub compressed_size: u64,
}

/// Writes files into a .vpak archive with zstd compression.
pub struct VpakWriter {
    file: BufWriter<std::fs::File>,
    entries: Vec<VpakEntry>,
    current_offset: u64,
}

impl VpakWriter {
    /// Create a new VpakWriter, writing a placeholder 20-byte header.
    pub fn new(output_path: &std::path::Path) -> Result<Self, String> {
        let f = std::fs::File::create(output_path)
            .map_err(|e| format!("Failed to create vpak file: {e}"))?;
        let mut writer = BufWriter::new(f);

        // Write placeholder header
        writer.write_all(VPAK_MAGIC).map_err(|e| format!("Write error: {e}"))?;
        writer.write_all(&VPAK_VERSION.to_le_bytes()).map_err(|e| format!("Write error: {e}"))?;
        writer.write_all(&0u32.to_le_bytes()).map_err(|e| format!("Write error: {e}"))?;
        writer.write_all(&0u64.to_le_bytes()).map_err(|e| format!("Write error: {e}"))?;

        Ok(Self {
            file: writer,
            entries: Vec::new(),
            current_offset: HEADER_SIZE,
        })
    }

    /// Add a file to the archive. Data is zstd-compressed before writing.
    pub fn add_file(&mut self, relative_path: &str, data: &[u8]) -> Result<(), String> {
        let compressed = zstd::encode_all(std::io::Cursor::new(data), 3)
            .map_err(|e| format!("Compression failed: {e}"))?;

        self.file.write_all(&compressed)
            .map_err(|e| format!("Write error: {e}"))?;

        self.entries.push(VpakEntry {
            path: relative_path.to_string(),
            offset: self.current_offset,
            size: data.len() as u64,
            compressed_size: compressed.len() as u64,
        });

        self.current_offset += compressed.len() as u64;
        Ok(())
    }

    /// Finalize the archive: write the compressed manifest, then update the header.
    pub fn finish(mut self) -> Result<(), String> {
        let manifest_offset = self.current_offset;
        let entry_count = self.entries.len() as u32;

        // Serialize entries as JSON, then zstd compress
        let json = serde_json::to_vec(&self.entries)
            .map_err(|e| format!("JSON serialize failed: {e}"))?;
        let compressed_manifest = zstd::encode_all(std::io::Cursor::new(&json), 3)
            .map_err(|e| format!("Manifest compression failed: {e}"))?;

        self.file.write_all(&compressed_manifest)
            .map_err(|e| format!("Write error: {e}"))?;

        // Seek back to header and update entry_count + manifest_offset
        self.file.seek(SeekFrom::Start(8))
            .map_err(|e| format!("Seek error: {e}"))?;
        self.file.write_all(&entry_count.to_le_bytes())
            .map_err(|e| format!("Write error: {e}"))?;
        self.file.write_all(&manifest_offset.to_le_bytes())
            .map_err(|e| format!("Write error: {e}"))?;

        self.file.flush().map_err(|e| format!("Flush error: {e}"))?;
        Ok(())
    }
}

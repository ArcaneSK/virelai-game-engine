use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};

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

/// Reads files from a .vpak archive.
pub struct VpakReader {
    file: std::fs::File,
    entries: HashMap<String, VpakEntry>,
}

impl VpakReader {
    /// Open a .vpak archive, reading and decompressing its manifest.
    pub fn open(path: &std::path::Path) -> Result<Self, String> {
        let mut file = std::fs::File::open(path)
            .map_err(|e| format!("Failed to open vpak file: {e}"))?;

        // Read 20-byte header
        let mut magic = [0u8; 4];
        file.read_exact(&mut magic).map_err(|e| format!("Read error: {e}"))?;
        if &magic != VPAK_MAGIC {
            return Err("Invalid vpak magic bytes".to_string());
        }

        let mut version_bytes = [0u8; 4];
        file.read_exact(&mut version_bytes).map_err(|e| format!("Read error: {e}"))?;
        let version = u32::from_le_bytes(version_bytes);
        if version != VPAK_VERSION {
            return Err(format!("Unsupported vpak version: {version}"));
        }

        let mut count_bytes = [0u8; 4];
        file.read_exact(&mut count_bytes).map_err(|e| format!("Read error: {e}"))?;
        let _entry_count = u32::from_le_bytes(count_bytes);

        let mut offset_bytes = [0u8; 8];
        file.read_exact(&mut offset_bytes).map_err(|e| format!("Read error: {e}"))?;
        let manifest_offset = u64::from_le_bytes(offset_bytes);

        // Seek to manifest and read to EOF
        file.seek(SeekFrom::Start(manifest_offset))
            .map_err(|e| format!("Seek error: {e}"))?;
        let mut compressed_manifest = Vec::new();
        file.read_to_end(&mut compressed_manifest)
            .map_err(|e| format!("Read error: {e}"))?;

        // Decompress and parse
        let manifest_json = zstd::decode_all(std::io::Cursor::new(&compressed_manifest))
            .map_err(|e| format!("Manifest decompression failed: {e}"))?;
        let entries_vec: Vec<VpakEntry> = serde_json::from_slice(&manifest_json)
            .map_err(|e| format!("Manifest parse failed: {e}"))?;

        let entries = entries_vec.into_iter().map(|e| (e.path.clone(), e)).collect();

        Ok(Self { file, entries })
    }

    /// Read and decompress a single entry by its relative path.
    pub fn read_entry(&mut self, relative_path: &str) -> Option<Vec<u8>> {
        let entry = self.entries.get(relative_path)?.clone();

        self.file.seek(SeekFrom::Start(entry.offset)).ok()?;
        let mut compressed = vec![0u8; entry.compressed_size as usize];
        self.file.read_exact(&mut compressed).ok()?;

        zstd::decode_all(std::io::Cursor::new(&compressed)).ok()
    }

    /// List all file paths in the archive.
    pub fn list_entries(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    /// Check if the archive contains a file at the given path.
    pub fn contains(&self, relative_path: &str) -> bool {
        self.entries.contains_key(relative_path)
    }
}

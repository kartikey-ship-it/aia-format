use serde::{Deserialize, Serialize};

/// AIA magic bytes: "AIA\x01"
pub const AIA_MAGIC: &[u8; 4] = b"AIA\x01";

/// AIA file format version
pub const AIA_VERSION: u16 = 1;

/// Metadata embedded in every .AIA file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiaHeader {
    pub version: u16,
    pub created_at: u64,
    pub title: String,
    pub author: String,
    pub description: String,
    pub content_hash: String,
    pub flags: AiaFlags,
}

/// Feature flags for the document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiaFlags {
    pub interactive: bool,
    pub persistent_state: bool,
    pub signed: bool,
    pub executable: bool,
}

impl Default for AiaFlags {
    fn default() -> Self {
        Self {
            interactive: true,
            persistent_state: false,
            signed: false,
            executable: true,
        }
    }
}

/// AIA file sections
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SectionType {
    Header = 0x01,
    WebBundle = 0x02,
    WasmModule = 0x03,
    PdfFace = 0x04,
    Signature = 0x05,
    StateData = 0x06,
    Manifest = 0x07,
    Asset = 0x10,
}

impl SectionType {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::Header),
            0x02 => Some(Self::WebBundle),
            0x03 => Some(Self::WasmModule),
            0x04 => Some(Self::PdfFace),
            0x05 => Some(Self::Signature),
            0x06 => Some(Self::StateData),
            0x07 => Some(Self::Manifest),
            0x10 => Some(Self::Asset),
            _ => None,
        }
    }
}

/// Binary section entry in the AIA container
#[derive(Debug, Clone)]
pub struct AiaSection {
    pub section_type: SectionType,
    pub offset: u64,
    pub length: u64,
    pub checksum: [u8; 32],
}

impl AiaSection {
    pub fn new(section_type: SectionType, offset: u64, length: u64, data: &[u8]) -> Self {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(data);
        let result = hasher.finalize();
        let mut checksum = [0u8; 32];
        checksum.copy_from_slice(&result);

        Self {
            section_type,
            offset,
            length,
            checksum,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(49);
        buf.push(self.section_type as u8);
        buf.extend_from_slice(&self.offset.to_le_bytes());
        buf.extend_from_slice(&self.length.to_le_bytes());
        buf.extend_from_slice(&self.checksum);
        buf
    }

    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 49 {
            return None;
        }
        let section_type = SectionType::from_u8(data[0])?;
        let mut offset = [0u8; 8];
        offset.copy_from_slice(&data[1..9]);
        let mut length = [0u8; 8];
        length.copy_from_slice(&data[9..17]);
        let mut checksum = [0u8; 32];
        checksum.copy_from_slice(&data[17..49]);

        Some(Self {
            section_type,
            offset: u64::from_le_bytes(offset),
            length: u64::from_le_bytes(length),
            checksum,
        })
    }
}

/// Represents a fully parsed .AIA document
#[derive(Debug, Clone)]
pub struct AiaDocument {
    pub header: AiaHeader,
    pub sections: Vec<AiaSection>,
    pub raw_data: Vec<u8>,
}

impl AiaDocument {
    /// Parse an AIA file from raw bytes
    pub fn parse(data: &[u8]) -> Result<Self, AiaError> {
        if data.len() < 8 {
            return Err(AiaError::TooSmall);
        }

        // Check for AIA magic at the beginning
        if &data[0..4] == AIA_MAGIC {
            return Self::parse_native(data);
        }

        // Check if it's a PDF polyglot (starts with %PDF)
        if &data[0..5] == b"%PDF-" {
            return Self::parse_polyglot(data);
        }

        Err(AiaError::InvalidFormat)
    }

    fn parse_native(data: &[u8]) -> Result<Self, AiaError> {
        let section_count = u16::from_le_bytes([data[4], data[5]]);
        let table_offset = 6usize;
        let table_size = section_count as usize * 49;

        if data.len() < table_offset + table_size {
            return Err(AiaError::Corrupted);
        }

        let mut sections = Vec::with_capacity(section_count as usize);
        for i in 0..section_count as usize {
            let start = table_offset + i * 49;
            let section = AiaSection::from_bytes(&data[start..start + 49])
                .ok_or(AiaError::Corrupted)?;
            sections.push(section);
        }

        // Read header section
        let header_section = sections
            .iter()
            .find(|s| s.section_type == SectionType::Header)
            .ok_or(AiaError::MissingHeader)?;

        let header_data = Self::read_section_data(data, header_section)?;
        let header: AiaHeader = serde_json::from_slice(header_data)
            .map_err(|_| AiaError::Corrupted)?;

        Ok(Self {
            header,
            sections,
            raw_data: data.to_vec(),
        })
    }

    fn parse_polyglot(data: &[u8]) -> Result<Self, AiaError> {
        // Find the AIA marker in the PDF
        // Look for %%AIA-SECTIONS%% marker followed by section table
        let marker = b"%%AIA-SECTIONS%%";
        let pos = data
            .windows(marker.len())
            .position(|w| w == marker)
            .ok_or(AiaError::NotAiaPolyglot)?;

        let table_start = pos + marker.len();
        let section_count = u16::from_le_bytes([data[table_start], data[table_start + 1]]);
        let table_offset = table_start + 2;

        let mut sections = Vec::with_capacity(section_count as usize);
        for i in 0..section_count as usize {
            let start = table_offset + i * 49;
            let section = AiaSection::from_bytes(&data[start..start + 49])
                .ok_or(AiaError::Corrupted)?;
            sections.push(section);
        }

        let header_section = sections
            .iter()
            .find(|s| s.section_type == SectionType::Header)
            .ok_or(AiaError::MissingHeader)?;

        let header_data = Self::read_section_data(data, header_section)?;
        let header: AiaHeader = serde_json::from_slice(header_data)
            .map_err(|_| AiaError::Corrupted)?;

        Ok(Self {
            header,
            sections,
            raw_data: data.to_vec(),
        })
    }

    pub fn read_section_data<'a>(data: &'a [u8], section: &AiaSection) -> Result<&'a [u8], AiaError> {
        let start = section.offset as usize;
        let end = start + section.length as usize;
        if end > data.len() {
            return Err(AiaError::Corrupted);
        }
        Ok(&data[start..end])
    }

    pub fn get_section(&self, section_type: SectionType) -> Option<&AiaSection> {
        self.sections.iter().find(|s| s.section_type == section_type)
    }

    pub fn get_webbundle(&self) -> Result<&[u8], AiaError> {
        let section = self.get_section(SectionType::WebBundle)
            .ok_or(AiaError::MissingSection("WebBundle"))?;
        Self::read_section_data(&self.raw_data, section)
    }

    pub fn get_pdf_face(&self) -> Result<&[u8], AiaError> {
        let section = self.get_section(SectionType::PdfFace)
            .ok_or(AiaError::MissingSection("PdfFace"))?;
        Self::read_section_data(&self.raw_data, section)
    }

    pub fn verify_checksums(&self) -> bool {
        use sha2::{Digest, Sha256};

        for section in &self.sections {
            if let Ok(data) = Self::read_section_data(&self.raw_data, section) {
                let mut hasher = Sha256::new();
                hasher.update(data);
                let result = hasher.finalize();
                if result.as_slice() != section.checksum {
                    return false;
                }
            } else {
                return false;
            }
        }
        true
    }

    /// Get the signature section data if present
    pub fn get_signature(&self) -> Option<crate::signing::AiaSignature> {
        // Look for %%AIA-SIG%% marker in the raw data
        let sig_marker = b"%%AIA-SIG%%";
        for i in 0..self.raw_data.len().saturating_sub(sig_marker.len()) {
            if &self.raw_data[i..i + sig_marker.len()] == sig_marker {
                let len_off = i + sig_marker.len();
                if len_off + 4 > self.raw_data.len() {
                    return None;
                }
                let sig_len = u32::from_le_bytes([
                    self.raw_data[len_off],
                    self.raw_data[len_off + 1],
                    self.raw_data[len_off + 2],
                    self.raw_data[len_off + 3],
                ]) as usize;
                let sig_start = len_off + 4;
                let sig_end = sig_start + sig_len;
                if sig_end > self.raw_data.len() {
                    return None;
                }
                return serde_json::from_slice(&self.raw_data[sig_start..sig_end]).ok();
            }
        }
        None
    }

    /// Verify the document's cryptographic signature
    pub fn verify_signature(&self) -> Result<(), crate::signing::SigningError> {
        let sig = self.get_signature()
            .ok_or(crate::signing::SigningError::NoSignature)?;

        // The signed content is everything except the signature section itself
        let signed_data = self.signable_content();
        crate::signing::verify(&signed_data, &sig)
    }

    /// Get the bytes that should be signed (everything except the signature itself)
    fn signable_content(&self) -> Vec<u8> {
        let sig_marker = b"%%AIA-SIG%%";
        // Find the signature marker and strip it (marker + length + json)
        for i in 0..self.raw_data.len().saturating_sub(sig_marker.len()) {
            if &self.raw_data[i..i + sig_marker.len()] == sig_marker {
                let len_off = i + sig_marker.len();
                if len_off + 4 > self.raw_data.len() {
                    break;
                }
                let sig_len = u32::from_le_bytes([
                    self.raw_data[len_off],
                    self.raw_data[len_off + 1],
                    self.raw_data[len_off + 2],
                    self.raw_data[len_off + 3],
                ]) as usize;
                let sig_total = sig_marker.len() + 4 + sig_len;
                let mut content = Vec::with_capacity(self.raw_data.len() - sig_total);
                content.extend_from_slice(&self.raw_data[..i]);
                content.extend_from_slice(&self.raw_data[i + sig_total..]);
                return content;
            }
        }
        self.raw_data.clone()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AiaError {
    #[error("Data too small to be an AIA file")]
    TooSmall,
    #[error("Invalid AIA format")]
    InvalidFormat,
    #[error("Corrupted AIA file")]
    Corrupted,
    #[error("Missing header section")]
    MissingHeader,
    #[error("Missing section: {0}")]
    MissingSection(&'static str),
    #[error("Not an AIA polyglot file")]
    NotAiaPolyglot,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

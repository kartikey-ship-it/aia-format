use serde::{Deserialize, Serialize};

/// Represents a WebBundle — the interactive content layer of an AIA document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebBundle {
    pub index: String,
    pub assets: Vec<WebAsset>,
    pub metadata: BundleMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebAsset {
    pub path: String,
    pub mime_type: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleMetadata {
    pub version: String,
    pub entry_point: String,
    pub csp: String,
}

impl Default for BundleMetadata {
    fn default() -> Self {
        Self {
            version: "1".to_string(),
            entry_point: "/index.html".to_string(),
            csp: "default-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'".to_string(),
        }
    }
}

impl WebBundle {
    pub fn new(index_html: &str) -> Self {
        Self {
            index: index_html.to_string(),
            assets: Vec::new(),
            metadata: BundleMetadata::default(),
        }
    }

    pub fn add_asset(mut self, path: &str, mime_type: &str, data: Vec<u8>) -> Self {
        self.assets.push(WebAsset {
            path: path.to_string(),
            mime_type: mime_type.to_string(),
            data,
        });
        self
    }

    pub fn with_entry_point(mut self, entry: &str) -> Self {
        self.metadata.entry_point = entry.to_string();
        self
    }

    /// Serialize the bundle to a compact binary format
    pub fn serialize(&self) -> Vec<u8> {
        // Simple binary format:
        // [4 bytes: asset_count]
        // [4 bytes: index_html_length][index_html_bytes]
        // For each asset:
        //   [1 byte: path_length][path_bytes]
        //   [1 byte: mime_length][mime_bytes]
        //   [4 bytes: data_length][data_bytes]
        // [metadata as JSON]

        let mut buf = Vec::new();

        // Asset count
        buf.extend_from_slice(&(self.assets.len() as u32).to_le_bytes());

        // Index HTML
        let index_bytes = self.index.as_bytes();
        buf.extend_from_slice(&(index_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(index_bytes);

        // Assets
        for asset in &self.assets {
            let path_bytes = asset.path.as_bytes();
            buf.push(path_bytes.len() as u8);
            buf.extend_from_slice(path_bytes);

            let mime_bytes = asset.mime_type.as_bytes();
            buf.push(mime_bytes.len() as u8);
            buf.extend_from_slice(mime_bytes);

            buf.extend_from_slice(&(asset.data.len() as u32).to_le_bytes());
            buf.extend_from_slice(&asset.data);
        }

        // Metadata
        let meta_json = serde_json::to_vec(&self.metadata).unwrap_or_default();
        buf.extend_from_slice(&(meta_json.len() as u32).to_le_bytes());
        buf.extend_from_slice(&meta_json);

        buf
    }

    /// Deserialize from binary format
    pub fn deserialize(data: &[u8]) -> Option<Self> {
        if data.len() < 4 {
            return None;
        }

        let mut pos = 0;

        // Asset count
        let asset_count = u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
        pos += 4;

        // Index HTML
        if data.len() < pos + 4 {
            return None;
        }
        let index_len = u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
        pos += 4;
        if data.len() < pos + index_len {
            return None;
        }
        let index = String::from_utf8(data[pos..pos + index_len].to_vec()).ok()?;
        pos += index_len;

        // Assets
        let mut assets = Vec::with_capacity(asset_count);
        for _ in 0..asset_count {
            if data.len() < pos + 1 {
                return None;
            }
            let path_len = data[pos] as usize;
            pos += 1;
            if data.len() < pos + path_len {
                return None;
            }
            let path = String::from_utf8(data[pos..pos + path_len].to_vec()).ok()?;
            pos += path_len;

            if data.len() < pos + 1 {
                return None;
            }
            let mime_len = data[pos] as usize;
            pos += 1;
            if data.len() < pos + mime_len {
                return None;
            }
            let mime_type = String::from_utf8(data[pos..pos + mime_len].to_vec()).ok()?;
            pos += mime_len;

            if data.len() < pos + 4 {
                return None;
            }
            let data_len = u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
            pos += 4;
            if data.len() < pos + data_len {
                return None;
            }
            let asset_data = data[pos..pos + data_len].to_vec();
            pos += data_len;

            assets.push(WebAsset {
                path,
                mime_type,
                data: asset_data,
            });
        }

        // Metadata
        let metadata = if data.len() >= pos + 4 {
            let meta_len = u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
            pos += 4;
            if data.len() >= pos + meta_len {
                serde_json::from_slice(&data[pos..pos + meta_len]).unwrap_or_default()
            } else {
                BundleMetadata::default()
            }
        } else {
            BundleMetadata::default()
        };

        Some(Self {
            index,
            assets,
            metadata,
        })
    }
}

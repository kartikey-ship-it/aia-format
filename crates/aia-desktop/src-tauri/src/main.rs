use aia_core::format::*;
use aia_core::pdf_polyglot::PdfPolyglot;
use aia_core::webbundle::WebBundle;
use serde::Serialize;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
struct DocInfo {
    title: String,
    author: String,
    version: u16,
    format: String,
    signed: bool,
    interactive: bool,
}

#[derive(Debug, Clone, Serialize)]
struct VerifyResult {
    checksums_ok: bool,
    signed: bool,
    signature_valid: bool,
    signer_id: Option<String>,
    public_key: Option<String>,
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct WebBundleInfo {
    html: String,
    assets: Vec<AssetInfo>,
}

#[derive(Debug, Clone, Serialize)]
struct AssetInfo {
    path: String,
    mime_type: String,
    data_b64: String,
}

struct AppState {
    doc: Option<AiaDocument>,
    raw_data: Vec<u8>,
}

#[tauri::command]
fn open_file_dialog() -> Result<String, String> {
    let path = rfd::FileDialog::new()
        .add_filter("AIA Documents", &["aia", "pdf"])
        .set_title("Open AIA Document")
        .pick_file()
        .ok_or("No file selected")?;

    path.to_str()
        .map(|s| s.to_string())
        .ok_or("Invalid path".to_string())
}

#[tauri::command]
fn open_file(state: tauri::State<Mutex<AppState>>, path: String) -> Result<DocInfo, String> {
    let data = std::fs::read(&path).map_err(|e| format!("Failed to read file: {}", e))?;
    let doc = AiaDocument::parse(&data).map_err(|e| format!("Failed to parse AIA: {}", e))?;

    let info = DocInfo {
        title: doc.header.title.clone(),
        author: doc.header.author.clone(),
        version: doc.header.version,
        format: if PdfPolyglot::is_polyglot(&data) {
            "PDF Polyglot".to_string()
        } else {
            "Native AIA".to_string()
        },
        signed: doc.get_signature().is_some(),
        interactive: doc.header.flags.interactive,
    };

    let mut app = state.lock().unwrap();
    app.doc = Some(doc);
    app.raw_data = data;
    Ok(info)
}

#[tauri::command]
fn verify_document(state: tauri::State<Mutex<AppState>>) -> Result<VerifyResult, String> {
    let app = state.lock().unwrap();
    let doc = app.doc.as_ref().ok_or("No document loaded")?;

    let checksums_ok = doc.verify_checksums();

    if let Some(sig) = doc.get_signature() {
        match doc.verify_signature() {
            Ok(()) => Ok(VerifyResult {
                checksums_ok,
                signed: true,
                signature_valid: true,
                signer_id: Some(sig.signer_id),
                public_key: Some(sig.public_key),
                error: None,
            }),
            Err(e) => Ok(VerifyResult {
                checksums_ok,
                signed: true,
                signature_valid: false,
                signer_id: Some(sig.signer_id),
                public_key: Some(sig.public_key),
                error: Some(e.to_string()),
            }),
        }
    } else {
        Ok(VerifyResult {
            checksums_ok,
            signed: false,
            signature_valid: false,
            signer_id: None,
            public_key: None,
            error: None,
        })
    }
}

#[tauri::command]
fn get_webbundle(state: tauri::State<Mutex<AppState>>) -> Result<WebBundleInfo, String> {
    let app = state.lock().unwrap();
    let doc = app.doc.as_ref().ok_or("No document loaded")?;

    let wb_data = doc.get_webbundle().map_err(|e| format!("No webbundle: {}", e))?;
    let bundle = WebBundle::deserialize(wb_data).ok_or("Failed to parse webbundle")?;

    let assets = bundle
        .assets
        .iter()
        .map(|a| AssetInfo {
            path: a.path.clone(),
            mime_type: a.mime_type.clone(),
            data_b64: base64_encode(&a.data),
        })
        .collect();

    Ok(WebBundleInfo {
        html: bundle.index,
        assets,
    })
}

#[tauri::command]
fn get_pdf_base64(state: tauri::State<Mutex<AppState>>) -> Result<String, String> {
    let app = state.lock().unwrap();
    if PdfPolyglot::is_polyglot(&app.raw_data) {
        Ok(base64_encode(&app.raw_data))
    } else {
        Err("No PDF face available".to_string())
    }
}

// Custom base64 implementation — avoids an extra crate dependency for a trivial encoding path.
fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);
        result.push(if chunk.len() > 1 { CHARS[((triple >> 6) & 0x3F) as usize] as char } else { '=' });
        result.push(if chunk.len() > 2 { CHARS[(triple & 0x3F) as usize] as char } else { '=' });
    }
    result
}

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(AppState {
            doc: None,
            raw_data: Vec::new(),
        }))
        .invoke_handler(tauri::generate_handler![
            open_file_dialog,
            open_file,
            verify_document,
            get_webbundle,
            get_pdf_base64,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

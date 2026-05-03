use aia_core::format::*;
use aia_core::pdf_polyglot::PdfPolyglot;
use aia_core::signing::{self, KeyPair};
use aia_core::webbundle::WebBundle;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "aia", version, about = "AIA Compiled Document Toolchain")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Pack files into an .AIA document
    Pack {
        #[arg(short, long, default_value = "document.aia")]
        output: PathBuf,
        #[arg(short, long, default_value = "Untitled")]
        title: String,
        #[arg(short = 'a', long, default_value = "Unknown")]
        author: String,
        #[arg(long)]
        html: Option<PathBuf>,
        #[arg(long)]
        css: Option<PathBuf>,
        #[arg(long)]
        js: Option<PathBuf>,
        #[arg(long)]
        pdf: Option<PathBuf>,
        /// Path to signing key (hex-encoded 32-byte secret)
        #[arg(long)]
        key: Option<PathBuf>,
        /// Signer identity string
        #[arg(long, default_value = "anonymous")]
        signer: String,
        #[arg(long, default_value_t = true)]
        polyglot: bool,
    },

    /// Generate a new Ed25519 signing key pair
    Keygen {
        /// Output path for the key file
        #[arg(short, long, default_value = "aia-key.txt")]
        output: PathBuf,
    },

    /// Sign an existing .AIA file
    Sign {
        /// Path to the .AIA file
        file: PathBuf,
        /// Path to signing key
        #[arg(short, long)]
        key: PathBuf,
        /// Signer identity
        #[arg(short, long, default_value = "anonymous")]
        signer: String,
        /// Output path (defaults to overwriting input)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Inspect an .AIA file
    Inspect {
        file: PathBuf,
        #[arg(long)]
        verbose: bool,
    },

    /// Verify checksums and signature in an .AIA file
    Verify {
        file: PathBuf,
    },

    /// Extract contents from an .AIA file
    Extract {
        file: PathBuf,
        #[arg(short, long, default_value = "./extracted")]
        output: PathBuf,
    },
}

fn load_key(path: &PathBuf) -> Result<KeyPair> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read key: {}", path.display()))?;
    let hex_str = content.trim();
    let bytes = hex::decode(hex_str)
        .with_context(|| "Key file must contain hex-encoded 32-byte secret key")?;
    if bytes.len() != 32 {
        anyhow::bail!("Key must be exactly 32 bytes (64 hex chars), got {}", bytes.len());
    }
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&bytes);
    Ok(KeyPair::from_bytes(&arr))
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Pack {
            output, title, author, html, css, js, pdf, key, signer, polyglot: _,
        } => {
            let html_content = match html {
                Some(ref path) => std::fs::read_to_string(path)
                    .with_context(|| format!("Failed to read HTML: {}", path.display()))?,
                None => DEFAULT_HTML.to_string(),
            };

            let mut bundle = WebBundle::new(&html_content);

            if let Some(ref css_path) = css {
                let css_data = std::fs::read(css_path)?;
                let css_str = String::from_utf8_lossy(&css_data).to_string();
                bundle = bundle.add_asset("style.css", "text/css", css_str.into_bytes());
            }

            if let Some(ref js_path) = js {
                let js_data = std::fs::read(js_path)?;
                let js_str = String::from_utf8_lossy(&js_data).to_string();
                bundle = bundle.add_asset("app.js", "text/javascript", js_str.into_bytes());
            }

            let webbundle_data = bundle.serialize();
            let content_hash = signing::hash_hex(&webbundle_data);

            let header = AiaHeader {
                version: AIA_VERSION,
                created_at: chrono::Utc::now().timestamp() as u64,
                title: title.clone(),
                author,
                description: format!("AIA Compiled Document: {}", title),
                content_hash,
                flags: AiaFlags {
                    signed: key.is_some(),
                    ..AiaFlags::default()
                },
            };

            let pdf_bytes = match pdf {
                Some(ref path) => std::fs::read(path)
                    .with_context(|| format!("Failed to read PDF: {}", path.display()))?,
                None => Vec::new(),
            };

            let data = PdfPolyglot::build(&pdf_bytes, &webbundle_data, &header)?;

            // Sign if key provided
            let final_data = if let Some(ref key_path) = key {
                let keypair = load_key(key_path)?;
                let sig = keypair.sign(&data, &signer);
                let sig_json = serde_json::to_vec(&sig)?;

                // We need to append a signature section
                // For simplicity in the polyglot, we inject it before xref
                let sig_marker = b"%%AIA-SIG%%";
                let eof_marker = b"%%EOF";

                let eof_pos = data
                    .windows(eof_marker.len())
                    .rposition(|w| w == eof_marker)
                    .ok_or_else(|| anyhow::anyhow!("No %%EOF found"))?;

                let mut signed = Vec::with_capacity(data.len() + sig_json.len() + 100);
                signed.extend_from_slice(&data[..eof_pos]);
                signed.extend_from_slice(sig_marker);
                signed.extend_from_slice(&(sig_json.len() as u32).to_le_bytes());
                signed.extend_from_slice(&sig_json);
                signed.extend_from_slice(&data[eof_pos..]);
                signed
            } else {
                data
            };

            std::fs::write(&output, &final_data)?;
            println!("Built PDF polyglot: {} ({} bytes)", output.display(), final_data.len());
            if !pdf_bytes.is_empty() {
                println!("  PDF face: {} bytes (rendered)", pdf_bytes.len());
            }
            if key.is_some() {
                println!("  Signed with Ed25519");
            }
            println!("  Opens as PDF in legacy readers");
            println!("  Opens as interactive in AIA viewers");
        }

        Commands::Keygen { output } => {
            let keypair = KeyPair::generate();
            let secret = keypair.secret_hex();
            let public = keypair.public_hex();

            std::fs::write(&output, &secret)?;
            println!("Key pair generated:");
            println!("  Secret: {} (saved to {})", &secret[..16], output.display());
            println!("  Public: {}", public);
            println!();
            println!("Keep the key file secret. Share the public key for verification.");
        }

        Commands::Sign { file, key, signer, output } => {
            let data = std::fs::read(&file)?;
            let _doc = AiaDocument::parse(&data)?;
            let keypair = load_key(&key)?;

            let sig = keypair.sign(&data, &signer);
            let sig_json = serde_json::to_vec(&sig)?;

            // Inject signature before %%EOF
            let eof_marker = b"%%EOF";
            let eof_pos = data
                .windows(eof_marker.len())
                .rposition(|w| w == eof_marker)
                .ok_or_else(|| anyhow::anyhow!("No %%EOF found — is this a polyglot?"))?;

            let mut signed = Vec::with_capacity(data.len() + sig_json.len() + 100);
            signed.extend_from_slice(&data[..eof_pos]);
            signed.extend_from_slice(b"%%AIA-SIG%%");
            signed.extend_from_slice(&(sig_json.len() as u32).to_le_bytes());
            signed.extend_from_slice(&sig_json);
            signed.extend_from_slice(&data[eof_pos..]);

            let out_path = output.as_ref().unwrap_or(&file);
            std::fs::write(out_path, &signed)?;
            println!("Signed: {}", out_path.display());
            println!("  Signer: {}", signer);
            println!("  Public key: {}", sig.public_key);
        }

        Commands::Inspect { file, verbose } => {
            let data = std::fs::read(&file)?;
            let doc = AiaDocument::parse(&data)?;

            println!("AIA Document Inspector");
            println!("======================");
            println!();
            println!("  Title:       {}", doc.header.title);
            println!("  Author:      {}", doc.header.author);
            println!("  Version:     {}", doc.header.version);
            println!("  Created:     {}", doc.header.created_at);
            println!("  Description: {}", doc.header.description);
            println!("  Hash:        {}", doc.header.content_hash);
            println!();
            println!("  Flags:");
            println!("    Interactive:      {}", doc.header.flags.interactive);
            println!("    Persistent State: {}", doc.header.flags.persistent_state);
            println!("    Signed:           {}", doc.header.flags.signed);
            println!("    Executable:       {}", doc.header.flags.executable);
            println!();
            println!("  Format:      {}", if PdfPolyglot::is_polyglot(&data) { "PDF Polyglot" } else { "Native AIA" });
            println!("  Sections:    {}", doc.sections.len());

            // Check for signature
            if let Some(sig) = doc.get_signature() {
                println!();
                println!("  Signature:");
                println!("    Signer:      {}", sig.signer_id);
                println!("    Public key:  {}...", &sig.public_key[..16]);
                println!("    Signed at:   {}", sig.signed_at);
                println!("    Content hash: {}...", &sig.content_hash[..16]);
            }

            println!();
            if verbose {
                for section in &doc.sections {
                    println!("  [{}] offset={} len={} hash={}...",
                        match section.section_type {
                            SectionType::Header => "Header",
                            SectionType::WebBundle => "WebBundle",
                            SectionType::WasmModule => "WasmModule",
                            SectionType::PdfFace => "PdfFace",
                            SectionType::Signature => "Signature",
                            SectionType::StateData => "StateData",
                            SectionType::Manifest => "Manifest",
                            SectionType::Asset => "Asset",
                        },
                        section.offset,
                        section.length,
                        &hex::encode(&section.checksum[..4]),
                    );
                }
            }
        }

        Commands::Verify { file } => {
            let data = std::fs::read(&file)?;
            let doc = AiaDocument::parse(&data)?;

            let mut all_good = true;

            // Check checksums
            if doc.verify_checksums() {
                println!("Checksums: OK");
            } else {
                println!("Checksums: FAILED");
                all_good = false;
            }

            // Check signature
            match doc.verify_signature() {
                Ok(()) => {
                    let sig = doc.get_signature().unwrap();
                    println!("Signature: VALID");
                    println!("  Signer: {}", sig.signer_id);
                    println!("  Key:    {}...", &sig.public_key[..16]);
                }
                Err(signing::SigningError::NoSignature) => {
                    println!("Signature: NONE (unsigned document)");
                }
                Err(e) => {
                    println!("Signature: INVALID ({})", e);
                    all_good = false;
                }
            }

            if !all_good {
                std::process::exit(1);
            }
        }

        Commands::Extract { file, output } => {
            let data = std::fs::read(&file)?;
            let doc = AiaDocument::parse(&data)?;

            std::fs::create_dir_all(&output)?;

            let header_path = output.join("header.json");
            let header_json = serde_json::to_string_pretty(&doc.header)?;
            std::fs::write(&header_path, header_json)?;
            println!("  -> {}", header_path.display());

            if let Ok(wb_data) = doc.get_webbundle() {
                if let Some(bundle) = WebBundle::deserialize(wb_data) {
                    let index_path = output.join("index.html");
                    std::fs::write(&index_path, &bundle.index)?;
                    println!("  -> {}", index_path.display());

                    for asset in &bundle.assets {
                        let asset_path = output.join(&asset.path);
                        if let Some(parent) = asset_path.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        std::fs::write(&asset_path, &asset.data)?;
                        println!("  -> {}", asset_path.display());
                    }
                }
            }

            println!("Extracted to {}", output.display());
        }
    }

    Ok(())
}

const DEFAULT_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>AIA Document</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
            background: #0a0a0a; color: #e0e0e0;
            min-height: 100vh; display: flex; align-items: center; justify-content: center;
        }
        .container { text-align: center; padding: 3rem; }
        h1 { font-size: 2.5rem; margin-bottom: 1rem; color: #fff; }
        .subtitle { color: #888; font-size: 1.1rem; margin-bottom: 2rem; }
        .badge {
            display: inline-block; background: #1a1a2e; border: 1px solid #333;
            padding: 0.5rem 1rem; border-radius: 8px; font-family: monospace;
            font-size: 0.9rem; color: #7c83ff;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>AIA Document</h1>
        <p class="subtitle">Compiled Interactive Application</p>
        <div class="badge">.AIA v1</div>
    </div>
</body>
</html>"#;

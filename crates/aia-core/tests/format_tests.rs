use aia_core::format::*;
use aia_core::pdf_polyglot::PdfPolyglot;
use aia_core::webbundle::WebBundle;

#[test]
fn test_webbundle_serialize_deserialize() {
    let bundle = WebBundle::new("<html><body><h1>Hello AIA</h1></body></html>")
        .add_asset("style.css", "text/css", b"body { font-family: sans-serif; }".to_vec())
        .add_asset("app.js", "text/javascript", b"console.log('AIA loaded');".to_vec());

    let serialized = bundle.serialize();
    let deserialized = WebBundle::deserialize(&serialized).expect("Failed to deserialize");

    assert_eq!(deserialized.index, bundle.index);
    assert_eq!(deserialized.assets.len(), 2);
    assert_eq!(deserialized.assets[0].path, "style.css");
    assert_eq!(deserialized.assets[1].path, "app.js");
}

#[test]
fn test_aia_section_roundtrip() {
    let data = b"test section data";
    let section = AiaSection::new(SectionType::WebBundle, 0, data.len() as u64, data);
    let bytes = section.to_bytes();
    let parsed = AiaSection::from_bytes(&bytes).expect("Failed to parse section");

    assert_eq!(parsed.section_type, SectionType::WebBundle);
    assert_eq!(parsed.offset, 0);
    assert_eq!(parsed.length, data.len() as u64);
    assert_eq!(parsed.checksum, section.checksum);
}

#[test]
fn test_pdf_polyglot_build() {
    let header = AiaHeader {
        version: AIA_VERSION,
        created_at: 1713600000,
        title: "Test Document".to_string(),
        author: "Test Author".to_string(),
        description: "A test AIA document".to_string(),
        content_hash: "abc123".to_string(),
        flags: AiaFlags::default(),
    };

    let bundle = WebBundle::new("<html><body>Interactive layer</body></html>");
    let webbundle_data = bundle.serialize();

    let pdf_data = PdfPolyglot::build(b"", &webbundle_data, &header)
        .expect("Failed to build PDF polyglot");

    // Should start with PDF header
    assert!(&pdf_data[0..5] == b"%PDF-");

    // Should contain AIA marker
    assert!(PdfPolyglot::is_polyglot(&pdf_data));

    // Should be parseable as AIA
    let doc = AiaDocument::parse(&pdf_data).expect("Failed to parse polyglot");
    assert_eq!(doc.header.title, "Test Document");
    assert_eq!(doc.header.author, "Test Author");
    assert!(doc.verify_checksums());
}

#[test]
fn test_signing_hash() {
    let data = b"important document content";
    let hash1 = aia_core::signing::hash_hex(data);
    let hash2 = aia_core::signing::hash_hex(data);
    assert_eq!(hash1, hash2);

    let different = b"different content";
    let hash3 = aia_core::signing::hash_hex(different);
    assert_ne!(hash1, hash3);
}

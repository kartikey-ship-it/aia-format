use crate::format::*;

/// Builds PDF polyglot files that are valid PDFs AND valid AIA containers.
///
/// The trick: A PDF reader ignores data that isn't referenced by the xref table.
/// We embed AIA sections as PDF stream objects, then reference them only from
/// an AIA-aware metadata marker. A legacy PDF reader sees a normal document.
/// An AIA reader finds the %%AIA-SECTIONS%% marker and extracts the interactive layer.
pub struct PdfPolyglot;

impl PdfPolyglot {
    pub fn build(
        pdf_page: &[u8],
        webbundle: &[u8],
        header: &AiaHeader,
    ) -> Result<Vec<u8>, AiaError> {
        let header_json = serde_json::to_vec(header).map_err(|_| AiaError::Corrupted)?;

        let mut buf = Vec::new();

        // PDF header (with binary comment so readers accept binary data)
        buf.extend_from_slice(b"%PDF-1.4\n");
        buf.extend_from_slice(b"%\xE2\xE3\xCF\xD3\n");

        let content_stream = if pdf_page.is_empty() {
            Self::default_content_stream()
        } else {
            pdf_page.to_vec()
        };

        // --- PDF Objects ---
        // Obj 1: Catalog
        let obj1 = buf.len();
        buf.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");

        // Obj 2: Pages
        let obj2 = buf.len();
        buf.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");

        // Obj 3: Page with Resources referencing font
        let obj3 = buf.len();
        buf.extend_from_slice(
            b"3 0 obj\n\
              << /Type /Page\n\
                 /Parent 2 0 R\n\
                 /MediaBox [0 0 612 792]\n\
                 /Resources << /Font << /F1 5 0 R >> >>\n\
                 /Contents 4 0 R\n\
              >>\n\
              endobj\n"
        );

        // Obj 4: Content stream
        let obj4 = buf.len();
        buf.extend_from_slice(
            format!("4 0 obj\n<< /Length {} >>\nstream\n", content_stream.len()).as_bytes()
        );
        buf.extend_from_slice(&content_stream);
        buf.extend_from_slice(b"\nendstream\nendobj\n");

        // Obj 5: Font (Helvetica)
        let obj5 = buf.len();
        buf.extend_from_slice(
            b"5 0 obj\n\
              << /Type /Font\n\
                 /Subtype /Type1\n\
                 /BaseFont /Helvetica\n\
              >>\n\
              endobj\n"
        );

        // Obj 6: AIA Header (hidden from PDF readers — not in xref catalog chain)
        let obj6 = buf.len();
        buf.extend_from_slice(
            format!("6 0 obj\n<< /Length {} >>\nstream\n", header_json.len()).as_bytes()
        );
        let header_stream_start = buf.len();
        buf.extend_from_slice(&header_json);
        let header_stream_end = buf.len();
        buf.extend_from_slice(b"\nendstream\nendobj\n");

        // Obj 7: WebBundle (hidden from PDF readers)
        let obj7 = buf.len();
        buf.extend_from_slice(
            format!("7 0 obj\n<< /Length {} >>\nstream\n", webbundle.len()).as_bytes()
        );
        let wb_stream_start = buf.len();
        buf.extend_from_slice(webbundle);
        let wb_stream_end = buf.len();
        buf.extend_from_slice(b"\nendstream\nendobj\n");

        // --- AIA section marker ---
        let _aia_pos = buf.len();
        buf.extend_from_slice(b"\n%%AIA-SECTIONS%%");
        buf.extend_from_slice(&2u16.to_le_bytes());

        let header_section = AiaSection::new(
            SectionType::Header,
            header_stream_start as u64,
            (header_stream_end - header_stream_start) as u64,
            &header_json,
        );
        buf.extend_from_slice(&header_section.to_bytes());

        let wb_section = AiaSection::new(
            SectionType::WebBundle,
            wb_stream_start as u64,
            (wb_stream_end - wb_stream_start) as u64,
            webbundle,
        );
        buf.extend_from_slice(&wb_section.to_bytes());

        // --- Cross-reference table ---
        let xref_offset = buf.len();
        let num_objs = 8; // objects 0..7
        buf.extend_from_slice(format!("xref\n0 {}\n", num_objs).as_bytes());
        buf.extend_from_slice(b"0000000000 65535 f \n");

        // Only catalog, pages, page, content, font are in xref (visible to PDF readers)
        // Obj 6 (header) and Obj 7 (webbundle) ARE in xref so the PDF is syntactically valid,
        // but they aren't reachable from the Catalog -> Pages -> Page chain,
        // so readers ignore their content.
        for off in [obj1, obj2, obj3, obj4, obj5, obj6, obj7] {
            buf.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }

        let trailer = format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            num_objs, xref_offset
        );
        buf.extend_from_slice(trailer.as_bytes());

        Ok(buf)
    }

    fn default_content_stream() -> Vec<u8> {
        // Properly formatted PDF content stream using Helvetica (/F1)
        b"BT\n\
          /F1 28 Tf\n\
          72 680 Td\n\
          (AIA Compiled Document) Tj\n\
          0 -45 Td\n\
          /F1 14 Tf\n\
          (This file is a compiled interactive application.) Tj\n\
          0 -24 Td\n\
          (It opens as this page in legacy PDF readers.) Tj\n\
          0 -24 Td\n\
          (Open it in an AIA Viewer to access the) Tj\n\
          0 -20 Td\n\
          (full interactive layer: charts, buttons, data.) Tj\n\
          0 -40 Td\n\
          /F1 11 Tf\n\
          (.AIA  v1.0  -  PDF Polyglot  -  WebBundle + WASM) Tj\n\
          ET"
            .to_vec()
    }

    pub fn is_polyglot(data: &[u8]) -> bool {
        if data.len() < 8 || &data[0..5] != b"%PDF-" {
            return false;
        }
        let marker = b"%%AIA-SECTIONS%%";
        data.windows(marker.len()).any(|w| w == marker)
    }

    pub fn extract_pdf(data: &[u8]) -> Result<&[u8], AiaError> {
        if &data[0..5] != b"%PDF-" {
            return Err(AiaError::InvalidFormat);
        }
        Ok(data)
    }
}

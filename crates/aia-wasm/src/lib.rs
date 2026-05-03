use aia_core::format::*;
use aia_core::pdf_polyglot::PdfPolyglot;
use aia_core::webbundle::WebBundle;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct AiaDocumentJs {
    inner: AiaDocument,
}

#[wasm_bindgen]
impl AiaDocumentJs {
    #[wasm_bindgen(constructor)]
    pub fn parse(data: &[u8]) -> Result<AiaDocumentJs, JsValue> {
        let doc = AiaDocument::parse(data)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(Self { inner: doc })
    }

    #[wasm_bindgen(getter)]
    pub fn title(&self) -> String {
        self.inner.header.title.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn author(&self) -> String {
        self.inner.header.author.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn version(&self) -> u16 {
        self.inner.header.version
    }

    #[wasm_bindgen(getter)]
    pub fn is_polyglot(&self) -> bool {
        PdfPolyglot::is_polyglot(&self.inner.raw_data)
    }

    #[wasm_bindgen(getter)]
    pub fn is_interactive(&self) -> bool {
        self.inner.header.flags.interactive
    }

    pub fn verify_checksums(&self) -> bool {
        self.inner.verify_checksums()
    }

    pub fn get_webbundle_html(&self) -> Result<String, JsValue> {
        let wb_data = self.inner.get_webbundle()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let bundle = WebBundle::deserialize(wb_data)
            .ok_or_else(|| JsValue::from_str("Failed to deserialize webbundle"))?;
        Ok(bundle.index)
    }

    pub fn get_webbundle_assets(&self) -> Result<JsValue, JsValue> {
        let wb_data = self.inner.get_webbundle()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let bundle = WebBundle::deserialize(wb_data)
            .ok_or_else(|| JsValue::from_str("Failed to deserialize webbundle"))?;

        let assets: Vec<Vec<String>> = bundle.assets.iter().map(|a| {
            vec![a.path.clone(), a.mime_type.clone()]
        }).collect();

        let value = serde_json::to_value(&assets)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        serde_wasm_bindgen::to_value(&value)
            .map_err(|e| JsValue::from_str(&format!("{}", e)))
    }

    pub fn get_asset_data(&self, path: &str) -> Result<Vec<u8>, JsValue> {
        let wb_data = self.inner.get_webbundle()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let bundle = WebBundle::deserialize(wb_data)
            .ok_or_else(|| JsValue::from_str("Failed to deserialize webbundle"))?;

        bundle.assets.iter()
            .find(|a| a.path == path)
            .map(|a| a.data.clone())
            .ok_or_else(|| JsValue::from_str(&format!("Asset not found: {}", path)))
    }
}

#[wasm_bindgen]
pub fn is_aia_file(data: &[u8]) -> bool {
    if data.len() < 8 {
        return false;
    }
    // Check native AIA format
    if &data[0..4] == AIA_MAGIC {
        return true;
    }
    // Check PDF polyglot
    if &data[0..5] == b"%PDF-" && PdfPolyglot::is_polyglot(data) {
        return true;
    }
    false
}

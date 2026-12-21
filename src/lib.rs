use wasm_bindgen::prelude::*;

#[derive(Debug, Clone)]
#[wasm_bindgen]
pub struct HtmlNode {
    tag: String,
    text: String,
}

#[wasm_bindgen]
impl HtmlNode {
    #[wasm_bindgen(constructor)]
    pub fn new(tag: &str, text: &str) -> Self {
        HtmlNode {
            tag: tag.to_string(),
            text: text.to_string(),
        }
    }

    pub fn get_tag(&self) -> String {
        self.tag.clone()
    }

    pub fn get_text(&self) -> String {
        self.text.clone()
    }
}

#[wasm_bindgen]
pub fn parse_simple_html(input: &str) -> HtmlNode {
    if let Some(start) = input.find("<p>") {
        if let Some(end) = input.find("</p>") {
            let text = &input[start + 3..end];
            return HtmlNode::new("p", text);
        }
    }
    HtmlNode::new("root", input)
}

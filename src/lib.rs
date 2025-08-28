use wasm_bindgen::prelude::*;

mod data;
mod converter;
mod word;

pub use word::{Word, TypedResult};

#[wasm_bindgen(js_name = kanaToRoman)]
pub fn kana_to_roman_js(kana: &str) -> JsValue {
    let result = converter::kana_to_roman(kana);
    serde_wasm_bindgen::to_value(&result).unwrap()
}
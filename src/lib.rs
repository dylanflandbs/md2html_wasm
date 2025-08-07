use pulldown_cmark::{Parser, html};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn markdown_to_html(input :&str) -> String{
    let parser = Parser::new(input);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}
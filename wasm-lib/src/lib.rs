use wasm_bindgen::prelude::*;
use std::fmt::Write;

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

/// Simple function to highlight a diff
/// 
/// This is a minimal implementation that just adds some basic styling
/// to diff lines. A full implementation would be much more complex.
#[wasm_bindgen]
pub fn process_diff(input: &str) -> Result<String, JsValue> {
    let mut output = String::new();
    
    // Add basic styling to diff lines
    for line in input.lines() {
        if line.starts_with("+++") || line.starts_with("---") {
            // File headers
            writeln!(output, "<span class=\"file-header\">{}</span>", line).map_err(|e| JsValue::from_str(&e.to_string()))?;
        } else if line.starts_with("@@") {
            // Hunk headers
            writeln!(output, "<span class=\"hunk-header\">{}</span>", line).map_err(|e| JsValue::from_str(&e.to_string()))?;
        } else if line.starts_with("+") {
            // Added lines
            writeln!(output, "<span class=\"added-line\">{}</span>", line).map_err(|e| JsValue::from_str(&e.to_string()))?;
        } else if line.starts_with("-") {
            // Removed lines
            writeln!(output, "<span class=\"removed-line\">{}</span>", line).map_err(|e| JsValue::from_str(&e.to_string()))?;
        } else {
            // Unchanged lines
            writeln!(output, "<span class=\"unchanged-line\">{}</span>", line).map_err(|e| JsValue::from_str(&e.to_string()))?;
        }
    }
    
    Ok(output)
}

/// Configuration options for processing diffs
#[wasm_bindgen]
pub struct DiffConfig {
    dark_mode: bool,
    show_line_numbers: bool,
    side_by_side: bool,
}

#[wasm_bindgen]
impl DiffConfig {
    #[wasm_bindgen(constructor)]
    pub fn new() -> DiffConfig {
        DiffConfig {
            dark_mode: false,
            show_line_numbers: false,
            side_by_side: false,
        }
    }
    
    #[wasm_bindgen(getter)]
    pub fn dark_mode(&self) -> bool {
        self.dark_mode
    }
    
    #[wasm_bindgen(setter)]
    pub fn set_dark_mode(&mut self, value: bool) {
        self.dark_mode = value;
    }
    
    #[wasm_bindgen(getter)]
    pub fn show_line_numbers(&self) -> bool {
        self.show_line_numbers
    }
    
    #[wasm_bindgen(setter)]
    pub fn set_show_line_numbers(&mut self, value: bool) {
        self.show_line_numbers = value;
    }
    
    #[wasm_bindgen(getter)]
    pub fn side_by_side(&self) -> bool {
        self.side_by_side
    }
    
    #[wasm_bindgen(setter)]
    pub fn set_side_by_side(&mut self, value: bool) {
        self.side_by_side = value;
    }
}

/// Process a diff with configuration options
#[wasm_bindgen]
pub fn process_diff_with_config(input: &str, config: &DiffConfig) -> Result<String, JsValue> {
    // For now, just delegate to the simple processor
    // In a full implementation, we would use the config options
    process_diff(input)
}
// Core delta functionality that works without system dependencies
// This module focuses on the essential diff parsing and formatting

use std::io::{BufRead, Cursor, Write};

use crate::config::Config;
use crate::delta::delta;

pub fn process_diff_string(input: &str, config: &Config) -> Result<String, Box<dyn std::error::Error>> {
    let cursor = Cursor::new(input.as_bytes().to_vec());
    let mut output = Vec::new();
    
    // Process the diff
    delta(
        cursor.byte_lines(),
        &mut output,
        config
    )?;
    
    // Convert output to string
    let result = String::from_utf8(output)?;
    Ok(result)
}

// A simplified config builder for WASM usage
pub struct SimpleConfigBuilder {
    dark: bool,
    light: bool,
    line_numbers: bool,
    side_by_side: bool,
    // Add other simple options as needed
}

impl SimpleConfigBuilder {
    pub fn new() -> Self {
        Self {
            dark: false,
            light: false,
            line_numbers: false,
            side_by_side: false,
        }
    }
    
    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = dark;
        self
    }
    
    pub fn light(mut self, light: bool) -> Self {
        self.light = light;
        self
    }
    
    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }
    
    pub fn side_by_side(mut self, side_by_side: bool) -> Self {
        self.side_by_side = side_by_side;
        self
    }
    
    pub fn build(&self) -> Result<Config, Box<dyn std::error::Error>> {
        // Create config from simple options
        // This would need to interface with delta's actual config system
        // In a minimal WASM build, we might use default options with some overrides
        
        // Create a minimal config for WASM using delta's internal config system
        use crate::cli::Opt;
        use crate::env::DeltaEnv;
        use clap::Parser;
        
        let args = {
            let mut base_args = vec!["delta".to_string()];
            if self.dark {
                base_args.push("--dark".to_string());
            }
            if self.light {
                base_args.push("--light".to_string());
            }
            if self.line_numbers {
                base_args.push("--line-numbers".to_string());
            }
            if self.side_by_side {
                base_args.push("--side-by-side".to_string());
            }
            base_args
        };
        
        let os_args: Vec<_> = args.iter().map(|s| std::ffi::OsString::from(s)).collect();
        let env = DeltaEnv::init();
        let assets = crate::utils::bat::assets::load_highlighting_assets();
        
        // Parse options without any system-dependent features
        let (_call, opt) = Opt::from_args_and_git_config(os_args, &env, assets);
        let opt = opt.unwrap_or_else(|| crate::config::delta_unreachable("Opt is set"));
        let config = Config::from(opt);
        
        Ok(config)
    }
}

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn format_diff(input: &str, dark: bool, light: bool, line_numbers: bool, side_by_side: bool) -> Result<String, wasm_bindgen::JsValue> {
    let config = SimpleConfigBuilder::new()
        .dark(dark)
        .light(light)
        .line_numbers(line_numbers)
        .side_by_side(side_by_side)
        .build()
        .map_err(|e| wasm_bindgen::JsValue::from_str(&e.to_string()))?;
    
    match process_diff_string(input, &config) {
        Ok(result) => Ok(result),
        Err(e) => Err(wasm_bindgen::JsValue::from_str(&format!("Error: {}", e))),
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(start)]
pub fn wasm_init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}
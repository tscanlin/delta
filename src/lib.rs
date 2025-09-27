// Core functionality for WASM

#[cfg(not(target_arch = "wasm32"))]
mod cli;
#[cfg(not(target_arch = "wasm32"))]
mod subcommands;

mod config;
mod delta;
mod env;
mod paint;
mod style;
mod utils;

// System-dependent modules that are excluded from WASM builds
#[cfg(not(target_arch = "wasm32"))]
mod align;
#[cfg(not(target_arch = "wasm32"))]
mod ansi;
#[cfg(not(target_arch = "wasm32"))]
mod color;
#[cfg(not(target_arch = "wasm32"))]
mod colors;
#[cfg(not(target_arch = "wasm32"))]
mod edits;
#[cfg(not(target_arch = "wasm32"))]
mod features;
#[cfg(not(target_arch = "wasm32"))]
mod format;
#[cfg(not(target_arch = "wasm32"))]
mod git_config;
#[cfg(not(target_arch = "wasm32"))]
mod handlers;
#[cfg(not(target_arch = "wasm32"))]
mod minusplus;
#[cfg(not(target_arch = "wasm32"))]
mod options;
#[cfg(not(target_arch = "wasm32"))]
mod parse_style;
#[cfg(not(target_arch = "wasm32"))]
mod parse_styles;
#[cfg(not(target_arch = "wasm32"))]
mod wrapping;
#[cfg(not(target_arch = "wasm32"))]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
pub use crate::cli::Opt;

pub fn fatal<T>(errmsg: T) -> !
where
    T: AsRef<str> + std::fmt::Display,
{
    #[cfg(not(test))]
    {
        eprintln!("{}", errmsg);
        // As in Config::error_exit_code: use 2 for error
        // because diff uses 0 and 1 for non-error.
        #[cfg(not(target_arch = "wasm32"))]
        std::process::exit(2);
        
        // In WASM, we panic since we can't exit
        #[cfg(target_arch = "wasm32")]
        panic!("{}", errmsg);
    }
    #[cfg(test)]
    panic!("{}", errmsg);
}

pub mod errors {
    pub use anyhow::{anyhow, Context, Error, Result};
}

// Core diff processing functionality
use std::io::{BufRead, Cursor};

use crate::config::Config;
use crate::delta::delta;

#[cfg(not(target_arch = "wasm32"))]
use crate::cli::Opt;

// Configuration builder for WASM (since we can't use CLI parsing in WASM)
#[cfg(target_arch = "wasm32")]
pub struct WasmConfigBuilder {
    pub dark: bool,
    pub light: bool,
    pub line_numbers: bool,
    pub side_by_side: bool,
    pub syntax_theme: Option<String>,
    pub paging_mode: String,
    pub tab_width: usize,
    pub max_line_length: usize,
}

#[cfg(target_arch = "wasm32")]
impl WasmConfigBuilder {
    pub fn new() -> Self {
        Self {
            dark: false,
            light: false,
            line_numbers: false,
            side_by_side: false,
            syntax_theme: None,
            paging_mode: "never".to_string(), // Default to never for WASM
            tab_width: 8,
            max_line_length: 1000, // Reasonable default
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

    pub fn syntax_theme(mut self, theme: Option<String>) -> Self {
        self.syntax_theme = theme;
        self
    }

    pub fn paging_mode(mut self, mode: &str) -> Self {
        self.paging_mode = mode.to_string();
        self
    }

    pub fn tab_width(mut self, width: usize) -> Self {
        self.tab_width = width;
        self
    }
}

#[cfg(target_arch = "wasm32")]
fn create_default_config() -> Config {
    use crate::env::DeltaEnv;
    use crate::utils::bat::assets::HighlightingAssets;
    
    let env = DeltaEnv::init();
    let assets = HighlightingAssets::from_cache_or_default();
    
    crate::config::Config::default_config(&env, assets)
}

#[cfg(not(target_arch = "wasm32"))]
fn create_config_from_args(config_args: Option<Vec<String>>) -> Result<Config, Box<dyn std::error::Error>> {
    use std::ffi::OsString;
    
    // Parse CLI arguments or use defaults
    let args = if let Some(args) = config_args {
        // Prepend a dummy command name to make it a proper argument list
        std::iter::once("delta".to_string()).chain(args.into_iter()).collect()
    } else {
        vec!["delta".to_string()]
    };
    
    // Convert to OsString as expected by the CLI
    let os_args: Vec<_> = args.iter().map(|s| OsString::from(s)).collect();
    
    // Initialize environment
    let env = crate::env::DeltaEnv::init();
    
    // Load assets
    let assets = crate::utils::bat::assets::load_highlighting_assets();
    
    // Parse options
    let (_call, opt) = crate::cli::Opt::from_args_and_git_config(os_args, &env, assets);
    let opt = opt.unwrap_or_else(|| crate::config::delta_unreachable("Opt is set"));
    let config = Config::from(opt);
    
    Ok(config)
}

#[cfg(target_arch = "wasm32")]
fn create_config_from_args(_config_args: Option<Vec<String>>) -> Result<Config, Box<dyn std::error::Error>> {
    // For WASM, we create a default config
    Ok(create_default_config())
}

/// Process a diff string and return the formatted output
/// 
/// # Arguments
/// 
/// * `input` - The diff input as a string slice
/// * `config_args` - Optional configuration arguments to customize delta behavior (ignored in WASM)
/// 
/// # Returns
/// 
/// A Result containing the formatted diff as a String, or an error
pub fn process_diff(input: &str, config_args: Option<Vec<String>>) -> Result<String, Box<dyn std::error::Error>> {
    // Create a cursor from the input string to make it readable
    let mut cursor = Cursor::new(input.as_bytes().to_vec());
    
    // Create config based on target platform
    let config = create_config_from_args(config_args)?;
    
    // Create a buffer to capture output
    let mut output = Vec::new();
    
    // Process the diff
    delta(
        cursor.byte_lines(),
        &mut output,
        &config
    )?;
    
    // Convert output to string
    let result = String::from_utf8(output)?;
    Ok(result)
}

/// Process a diff from a reader and write to a writer
/// 
/// This function provides more control over input/output
pub fn process_diff_io<R, W>(mut reader: R, writer: &mut W, config_args: Option<Vec<String>>) -> Result<(), Box<dyn std::error::Error>>
where
    R: BufRead,
    W: std::io::Write,
{
    // Create config based on target platform
    let config = create_config_from_args(config_args)?;
    
    // Process the diff
    delta(
        reader.byte_lines(),
        writer,
        &config
    )?;
    
    Ok(())
}

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn process_diff_wasm(input: &str, config_args: Option<String>) -> Result<String, wasm_bindgen::JsValue> {
    use std::str::FromStr;
    
    let args = if let Some(config_str) = config_args {
        // Split the config string by spaces to get individual arguments
        config_str.split_whitespace().map(|s| s.to_string()).collect()
    } else {
        Vec::new()
    };
    
    match process_diff(input, Some(args)) {
        Ok(result) => Ok(result),
        Err(e) => Err(wasm_bindgen::JsValue::from_str(&format!("Error: {}", e))),
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(start)]
pub fn init_panic_hook() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}
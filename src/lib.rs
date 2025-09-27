// Core functionality for WASM

mod cli;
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
mod subcommands;
#[cfg(not(target_arch = "wasm32"))]
mod tests;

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

/// Process a diff string and return the formatted output
/// 
/// # Arguments
/// 
/// * `input` - The diff input as a string slice
/// * `config_args` - Optional configuration arguments to customize delta behavior
/// 
/// # Returns
/// 
/// A Result containing the formatted diff as a String, or an error
pub fn process_diff(input: &str, config_args: Option<Vec<String>>) -> Result<String, Box<dyn std::error::Error>> {
    // Create a cursor from the input string to make it readable
    let mut cursor = Cursor::new(input.as_bytes().to_vec());
    
    // Parse CLI arguments or use defaults
    let args = if let Some(args) = config_args {
        // Prepend a dummy command name to make it a proper argument list
        std::iter::once("delta".to_string()).chain(args.into_iter()).collect()
    } else {
        vec!["delta".to_string()]
    };
    
    // Convert to OsString as expected by the CLI
    let os_args: Vec<_> = args.iter().map(|s| std::ffi::OsString::from(s)).collect();
    
    // Initialize environment
    let env = crate::env::DeltaEnv::init();
    
    // Load assets
    let assets = crate::utils::bat::assets::load_highlighting_assets();
    
    // Parse options
    let (_call, opt) = crate::cli::Opt::from_args_and_git_config(os_args, &env, assets);
    let opt = opt.unwrap_or_else(|| crate::config::delta_unreachable("Opt is set"));
    let config = Config::from(opt);
    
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
    // Parse CLI arguments or use defaults
    let args = if let Some(args) = config_args {
        // Prepend a dummy command name to make it a proper argument list
        std::iter::once("delta".to_string()).chain(args.into_iter()).collect()
    } else {
        vec!["delta".to_string()]
    };
    
    // Convert to OsString as expected by the CLI
    let os_args: Vec<_> = args.iter().map(|s| std::ffi::OsString::from(s)).collect();
    
    // Initialize environment
    let env = crate::env::DeltaEnv::init();
    
    // Load assets
    let assets = crate::utils::bat::assets::load_highlighting_assets();
    
    // Parse options
    let (_call, opt) = crate::cli::Opt::from_args_and_git_config(os_args, &env, assets);
    let opt = opt.unwrap_or_else(|| crate::config::delta_unreachable("Opt is set"));
    let config = Config::from(opt);
    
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
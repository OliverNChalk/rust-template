use std::path::PathBuf;

use clap::{Parser, ValueHint};

#[derive(Debug, Parser)]
#[command(version = toolbox::version!(), long_version = toolbox::long_version!())]
pub(crate) struct Args {
    /// Path to config file.
    #[arg(long, value_hint = ValueHint::FilePath)]
    pub(crate) config: PathBuf,
}

use std::path::PathBuf;

use clap::{Parser, ValueHint};

#[derive(Debug, Parser)]
#[command(version = oc_version::version!(), long_version = oc_version::long_version!())]
pub(crate) struct Args {
    /// Path to config file.
    #[arg(long, value_hint = ValueHint::FilePath)]
    pub(crate) config: PathBuf,
}

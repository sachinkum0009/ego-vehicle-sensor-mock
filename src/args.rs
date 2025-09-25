use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "sensor-up",
    version,
    about = "Load a SensorUpConfigFile from a JSON5 file"
)]
pub struct Args {
    #[arg(value_name = "CONFIG.json5")]
    pub config: PathBuf,
}

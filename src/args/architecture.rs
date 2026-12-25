use clap::ValueEnum;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Architecture {
    #[value(name = "32bit")]
    X86,
    #[value(name = "64bit")]
    X64,
    #[value(name = "arm64")]
    Arm64,
}

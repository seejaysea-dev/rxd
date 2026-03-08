use clap::Parser;

#[derive(Parser)]
pub struct RxdArgs {
    #[arg(required = true)]
    pub in_file: String,

    #[arg(short, long, default_value_t = false)]
    pub dump: bool,
}

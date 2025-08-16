use clap::{Parser, ValueEnum};
use mimalloc::MiMalloc;
use std::io::Write;
use uuid::Uuid;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(short, value_enum, default_value_t = UuidVersion::V4)]
    r#type: UuidVersion,
    #[arg(short = 'C', value_enum, default_value_t = Case::Lower)]
    case: Case,
    #[arg(short = 'c', default_value_t = 1)]
    count: u64,
    #[arg(short, value_enum, default_value_t = Style::Hyphenated)]
    style: Style,
}

#[derive(Clone, ValueEnum)]
enum UuidVersion {
    V4,
    V7,
}

#[derive(Clone, ValueEnum)]
enum Case {
    Lower,
    Upper,
}

#[derive(Clone, ValueEnum)]
enum Style {
    Simple,
    Hyphenated,
    Braced,
    Urn,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mut buffer = Uuid::encode_buffer();
    let mut writer_buffer = std::io::BufWriter::new(std::io::stdout().lock());
    for _ in 0..cli.count {
        let uuid = match &cli.r#type {
            UuidVersion::V4 => Uuid::new_v4(),
            UuidVersion::V7 => Uuid::now_v7(),
        };
        let result = match (&cli.style, &cli.case) {
            (Style::Simple, Case::Lower) => uuid.simple().encode_lower(&mut buffer),
            (Style::Simple, Case::Upper) => uuid.simple().encode_upper(&mut buffer),
            (Style::Hyphenated, Case::Lower) => uuid.hyphenated().encode_lower(&mut buffer),
            (Style::Hyphenated, Case::Upper) => uuid.hyphenated().encode_upper(&mut buffer),
            (Style::Braced, Case::Lower) => uuid.braced().encode_lower(&mut buffer),
            (Style::Braced, Case::Upper) => uuid.braced().encode_upper(&mut buffer),
            (Style::Urn, Case::Lower) => uuid.urn().encode_lower(&mut buffer),
            (Style::Urn, Case::Upper) => uuid.urn().encode_upper(&mut buffer),
        };
        writeln!(&mut writer_buffer, "{}", result)?;
    }
    Ok(())
}

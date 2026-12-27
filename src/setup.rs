use std::net::SocketAddrV4;

use clap::{Parser, Subcommand};
use fern::colors::{Color, ColoredLevelConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing_subscriber::prelude::*;

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::{Error, Exit, Result};

pub fn setup() -> Result<()>
{
    better_panic::install();

    // color_backtrace::install();
    color_eyre::install()?;

    setup_rustls_provider()?;
    setup_tracing();
    setup_logging()?;

    Ok(())
}
fn fern_color_from_rgb_triple(r: u8, g: u8, b: u8) -> Color
{
    Color::TrueColor { r, g, b }
}
fn setup_tracing()
{
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| {
                    format!("{}=debug", env!("CARGO_CRATE_NAME")).into()
                }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
fn setup_rustls_provider() -> Result<()>
{
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");
    Ok(())
}
fn setup_logging() -> Result<()>
{
    let colors = ColoredLevelConfig::new()
        .info(fern_color_from_rgb_triple(225, 255, 91))
        .warn(fern_color_from_rgb_triple(255, 224, 82)) //Color::Yellow)
        // .error(fern_color_from_rgb_triple(161, 59, 59)) // (Color::Red)
        .error(fern_color_from_rgb_triple(204, 53, 0)) // (Color::Red)
        .debug(fern_color_from_rgb_triple(0, 196, 255));

    fern::Dispatch::new()
        .format(move |out, message, record| {
            out.finish(format_args!(
                "[{}][{}][{}] {}",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                record.target(),
                colors.color(record.level()), // Applies the color to the log level
                message
            ))
        })
        .level(log::LevelFilter::Info)
        .chain(std::io::stdout())
        .apply()?;
    Ok(())
}

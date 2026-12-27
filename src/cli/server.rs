use std::collections::HashMap;
use std::net::{SocketAddr, SocketAddrV4};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum_server::tls_rustls::RustlsConfig;
use clap::{ArgAction, Args, Parser, Subcommand};
use fern::colors::{Color, ColoredLevelConfig};
use iocore::Path;
use owo_colors::OwoColorize;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::server::{main, redirect_http_to_https};
use crate::{Error, Exit, Result};

#[derive(Parser, Debug, Clone)]
#[command(disable_help_flag = true)]
pub struct ServerOpt
{
    #[arg(
        short = 'c',
        long,
        default_value = ".certs/t1-g-google.pem"
    )]
    cert_path: Option<iocore::Path>,

    #[arg(
        short = 'k',
        long,
        default_value = ".certs/t1-g-google.keypair.pem"
    )]
    cert_keypair_path: Option<iocore::Path>,

    #[arg(
        short,
        long,
        default_value = "0.0.0.0"
    )]
    host: std::net::Ipv4Addr,

    #[arg(
        short,
        long,
        default_value = "8443"
    )]
    port: u16,

    #[arg(
        long,
        help = "use ports 80 and 443 for http and https respectively"
    )]
    production: bool,

    #[arg(short = '?', long = "help", action = ArgAction::Help)]
    help: Option<bool>,
}
#[derive(Parser, Debug, Clone, Copy)]
pub struct Ports
{
    pub http: u16,
    pub https: u16,
}

impl ServerOpt
{
    pub fn cert_path(&self) -> Path
    {
        self.cert_path
            .clone()
            .unwrap_or_else(|| Path::new("~/.config/certmint/t1-g-google.pem"))
    }

    pub fn cert_keypair_path(&self) -> Path
    {
        self.cert_keypair_path.clone().unwrap_or_else(|| {
            Path::new("~/.config/certmint/t1-g-google.keypair.pem")
        })
    }

    pub fn host(&self) -> std::net::Ipv4Addr
    {
        self.host
    }

    pub fn port(&self) -> u16
    {
        self.port
    }

    pub fn bind_addr(&self) -> SocketAddr
    {
        SocketAddr::V4(SocketAddrV4::new(self.host(), self.port()))
    }

    pub fn ports(&self) -> Ports
    {
        if self.production
        {
            Ports {
                http: 80,
                https: 443,
            }
        }
        else
        {
            Ports {
                http: 7878,
                https: 3000,
            }
        }
    }

    pub fn addr(&self) -> std::net::SocketAddr
    {
        SocketAddr::V4(SocketAddrV4::new(self.host, self.port))
    }

    pub fn setup_redirect(&self)
    {
        tokio::spawn(redirect_http_to_https(self.ports()));
    }

    pub async fn get_rustls_config(&self) -> Result<RustlsConfig>
    {
        let config = RustlsConfig::from_pem_file(
            self.cert_path(),
            self.cert_keypair_path(),
        )
        .await?;
        Ok(config)
    }
}
impl ParserDispatcher<Error> for ServerOpt
{
    fn dispatch(&self) -> Result<()>
    {
        let http_addr = format!(
            "http://{host}:{port}",
            host = self.host(),
            port = self.port()
        )
        .truecolor(141, 204, 48)
        .to_string();
        let banner = "listening on".truecolor(37, 166, 197).to_string();
        eprintln!("{banner} {http_addr}",);
        let bind_addr = self.bind_addr();
        let mut rt = tokio::runtime::Runtime::new()?;
        let mut cli = ServerOpt::parse();
        rt.block_on(async {
            main(cli).await.expect("tokio main");
        });
        Ok(())
    }
}

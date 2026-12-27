use std::net::SocketAddrV4;

use clap::{Parser, Subcommand};
use fern::colors::{Color, ColoredLevelConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::cli::commands::ServerOpt;
use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::server::main;
use crate::{Error, Exit, Result, setup};

#[derive(Parser, Debug, Clone)]
#[command(
    author,
    version,
    about,
    long_about = "certmint command-line"
)]
pub struct Application
{
    #[command(subcommand)]
    command: TopLevelCommand,
}

impl Application
{
    pub fn command(&self) -> TopLevelCommand
    {
        self.command.clone()
    }
}

impl ParserDispatcher<Error> for Application
{
    fn dispatch(&self) -> Result<()>
    {
        self.command.dispatch()?;

        Ok(())
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum TopLevelCommand
{
    Server(ServerOpt),
}
impl SubcommandDispatcher<Error> for TopLevelCommand
{
    fn dispatch(&self) -> Result<()>
    {
        match self
        {
            TopLevelCommand::Server(op) => op.dispatch()?,
        }
        Ok(())
    }
}

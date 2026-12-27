use clap::{Parser, Subcommand};

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::{Error, Exit, GenOptCli, GenSpec, Result, ServerOpt};
pub use crate::{InfoOptCli, ListNativeOptCli, OidsOptCli, FetchOptCli};

#[derive(Parser, Debug, Clone)]
#[command(
    author,
    version,
    about,
    long_about = "rustls-poc-pki command-line"
)]
pub struct Cli
{
    #[command(subcommand)]
    command: Command,
}
impl Cli
{
    pub fn command(&self) -> Command
    {
        self.command.clone()
    }
}

impl ParserDispatcher<Error> for Cli
{
    fn dispatch(&self) -> Result<()>
    {
        self.command.dispatch()?;

        Ok(())
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum Command
{
    #[clap(
        about = "generates certificate from command-line options and \
                 optionally produce a spec for automated generation via \
                 from-spec"
    )]
    Gen(GenOptCli),

    #[clap(about = "lists certificate or key info")]
    Info(InfoOptCli),

    #[clap(
        about = "automatically generates certificate from spec produced with \
                 the `gen` command"
    )]
    FromSpec(GenSpec),

    #[clap(about = "lists certificate or key info")]
    ListNative(ListNativeOptCli),

    #[clap(about = "lists certificate or key info")]
    Server(ServerOpt),

    #[clap(about = "lists OIDS")]
    Oids(OidsOptCli),

    #[clap(about = "fetches certificate from hostname")]
    Fetch(FetchOptCli),

}
impl SubcommandDispatcher<Error> for Command
{
    fn dispatch(&self) -> Result<()>
    {
        match self
        {
            Command::Gen(op) => op.dispatch()?,
            Command::Info(op) => op.dispatch()?,
            Command::FromSpec(op) => op.dispatch()?,
            Command::ListNative(op) => op.dispatch()?,
            Command::Server(op) => op.dispatch()?,
            Command::Oids(op) => op.dispatch()?,
            Command::Fetch(op) => op.dispatch()?,
        }
        Ok(())
    }
}

use clap::{Args, Parser, Subcommand};

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::{Error, Exit, GenOptCli, GenSpec, Result};

#[derive(Args, Debug, Clone)]
pub struct GenSubcommands
{
    #[arg(help = "gen subcommand")]
    command: GenCommands,
}
impl ArgsDispatcher<Error> for GenSubcommands
{
    fn dispatch(&self) -> Result<()>
    {
        self.command.dispatch()?;
        Ok(())
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum GenCommands
{
    #[clap(
        about = "generates certificate from command-line options and produce \
                 a spec"
    )]
    Cli(GenOptCli),
    #[clap(about = "generates certificate from spec output from `gen cli'")]
    Spec(GenSpec),
}
impl SubcommandDispatcher<Error> for GenCommands
{
    fn dispatch(&self) -> Result<()>
    {
        match self
        {
            GenCommands::Cli(op) => op.dispatch()?,
            GenCommands::Spec(op) => op.dispatch()?,
        }
        Ok(())
    }
}

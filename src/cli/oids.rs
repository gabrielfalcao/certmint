use clap::Parser;

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::{print_sorted_oids, Result, Error};

#[derive(Parser, Debug, Clone)]
pub struct OidsOptCli {}
impl OidsOptCli {}
impl ParserDispatcher<Error> for OidsOptCli
{
    fn dispatch(&self) -> Result<()>
    {
        print_sorted_oids();
        Ok(())
    }
}

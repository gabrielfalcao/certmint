#[doc(hidden)]
pub(crate) mod parser;
#[doc(inline)]
pub use parser::{Cli, Command};

pub(crate) mod generate;
pub use generate::{GenOptCli, GenSpec};

pub(crate) mod info;
pub use info::InfoOptCli;

pub(crate) mod list_native;
pub use list_native::ListNativeOptCli;

pub(crate) mod server;
pub use server::{Ports, ServerOpt};

pub(crate) mod oids;
pub use oids::OidsOptCli;

pub(crate) mod fetch;
pub use fetch::FetchOptCli;

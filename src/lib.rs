#![allow(unused)]
pub mod errors;
pub use errors::{Error, Exit, Result};
pub mod dispatch;
pub use dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};

pub mod slug;
pub use slug::{
    regex_pattern, slugify, slugify_string, string_pattern, DEFAULT_SEPARATOR,
};

#[doc(hidden)]
pub mod util;
#[doc(inline)]
pub use util::{
    days_to_seconds, dn_type_to_string, dn_value_to_string,
    parse_hexadecimal_string_into_bytes, parse_offset_datetime_rfc3339,
};

pub mod pki;
pub use pki::{CertGenInputOpts, CertGenOutput};

pub mod cli;
pub use cli::{
    Cli, Command, FetchOptCli, GenOptCli, GenSpec, InfoOptCli,
    ListNativeOptCli, OidsOptCli, Ports, ServerOpt,
};

pub mod cert_info;
pub use cert_info::{
    display_deep_parsed_der_file, display_der_file, display_pem_file,
    display_x509_certificate, iter_attributes_to_strings,
    CertificateExtensionInformation, CertificateInformation,
    CertificateIssuerInformation,
};

pub mod server;
pub use server::{
    config_key_handler, index_handler, main, redirect_http_to_https,
};

pub(crate) mod tls;
pub use tls::{print_sorted_oids, sorted_oids, Oid, OIDS};

pub(crate) mod key_logger;
pub use key_logger::{Entry, JsonKeyLogger};

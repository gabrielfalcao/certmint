use std::fmt::Display;

use serde::{Deserialize, Serialize};
use x509_parser::prelude::X509Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Error
{
    CommandLineError(String),
    DeserializationError(String),
    IOError(String),
    JsonError(String),
    ParseError(String),
    RcgenError(String),
    SanitationError(String),
    RegexError(String),
    RuntimeError(String),
    RustlsError(String),
    RustlsPemfileError(String),
    SerializationError(String),
    TimeError(String),
    WebpkiError(String),
    YamlError(String),
    SaveError(String),
    TomlDeserializationError(String),
    TomlSerializationError(String),
    OutputError(String),
    LoadError(String),
    ReqwestError(String),
}
impl Display for Error
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result
    {
        write!(
            f,
            "{}: {}",
            self.variant(),
            match self
            {
                Error::CommandLineError(e) => e.to_string(),
                Error::DeserializationError(e) => e.to_string(),
                Error::IOError(e) => e.to_string(),
                Error::JsonError(e) => e.to_string(),
                Error::ParseError(e) => e.to_string(),
                Error::RcgenError(e) => e.to_string(),
                Error::SanitationError(e) => e.to_string(),
                Error::RegexError(e) => e.to_string(),
                Error::RuntimeError(e) => e.to_string(),
                Error::RustlsError(e) => e.to_string(),
                Error::RustlsPemfileError(e) => e.to_string(),
                Error::SerializationError(e) => e.to_string(),
                Error::TimeError(e) => e.to_string(),
                Error::WebpkiError(e) => e.to_string(),
                Error::YamlError(e) => e.to_string(),
                Error::SaveError(e) => e.to_string(),
                Error::TomlDeserializationError(e) => e.to_string(),
                Error::TomlSerializationError(e) => e.to_string(),
                Error::OutputError(e) => e.to_string(),
                Error::LoadError(e) => e.to_string(),
                Error::ReqwestError(e) => e.to_string(),
            }
        )
    }
}
impl Error
{
    pub fn variant(&self) -> String
    {
        match self
        {
            Error::CommandLineError(_) => "CommandLineError",
            Error::DeserializationError(_) => "DeserializationError",
            Error::IOError(_) => "IOError",
            Error::JsonError(_) => "JsonError",
            Error::ParseError(_) => "ParseError",
            Error::RcgenError(_) => "RcgenError",
            Error::SanitationError(_) => "SanitationError",
            Error::RegexError(_) => "RegexError",
            Error::RuntimeError(_) => "RuntimeError",
            Error::RustlsError(_) => "RustlsError",
            Error::RustlsPemfileError(_) => "RustlsPemfileError",
            Error::SerializationError(_) => "SerializationError",
            Error::TimeError(_) => "TimeError",
            Error::WebpkiError(_) => "WebpkiError",
            Error::YamlError(_) => "YamlError",
            Error::SaveError(_) => "SaveError",
            Error::TomlDeserializationError(_) => "TomlDeserializationError",
            Error::TomlSerializationError(_) => "TomlSerializationError",
            Error::OutputError(_) => "OutputError",
            Error::LoadError(_) => "LoadError",
            Error::ReqwestError(_) => "ReqwestError",
        }
        .to_string()
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error
{
    fn from(e: std::io::Error) -> Self
    {
        Error::IOError(e.to_string())
    }
}
impl From<iocore::Error> for Error
{
    fn from(e: iocore::Error) -> Self
    {
        Error::IOError(e.to_string())
    }
}
impl From<reqwest::Error> for Error
{
    fn from(e: reqwest::Error) -> Self
    {
        Error::ReqwestError(e.to_string())
    }
}
impl From<rcgen::Error> for Error
{
    fn from(e: rcgen::Error) -> Self
    {
        Error::RcgenError(e.to_string())
    }
}
impl From<sanitation::Error> for Error
{
    fn from(e: sanitation::Error) -> Self
    {
        Error::SanitationError(e.to_string())
    }
}

impl From<time::error::ComponentRange> for Error
{
    fn from(e: time::error::ComponentRange) -> Self
    {
        Error::TimeError(e.to_string())
    }
}
impl From<regex::Error> for Error
{
    fn from(e: regex::Error) -> Self
    {
        Error::RegexError(e.to_string())
    }
}
impl From<hex::FromHexError> for Error
{
    fn from(e: hex::FromHexError) -> Self
    {
        Error::ParseError(e.to_string())
    }
}
impl From<serde_json::Error> for Error
{
    fn from(e: serde_json::Error) -> Self
    {
        Error::JsonError(e.to_string())
    }
}
impl From<serde_yaml::Error> for Error
{
    fn from(e: serde_yaml::Error) -> Self
    {
        Error::YamlError(e.to_string())
    }
}
impl From<toml::ser::Error> for Error
{
    fn from(e: toml::ser::Error) -> Self
    {
        Error::TomlSerializationError(e.to_string())
    }
}
impl From<toml::de::Error> for Error
{
    fn from(e: toml::de::Error) -> Self
    {
        Error::TomlDeserializationError(e.to_string())
    }
}
impl From<x509_parser::asn1_rs::Err<X509Error>> for Error
{
    fn from(e: x509_parser::asn1_rs::Err<X509Error>) -> Error
    {
        Error::RustlsError(e.to_string())
    }
}
impl From<X509Error> for Error
{
    fn from(e: X509Error) -> Error
    {
        Error::RustlsError(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone)]
pub enum Exit
{
    Success,
    Error(Error),
}
impl std::process::Termination for Exit
{
    fn report(self) -> std::process::ExitCode
    {
        match &self
        {
            Exit::Success => std::process::ExitCode::from(0),
            Exit::Error(error) =>
            {
                eprintln!("{}", error);
                std::process::ExitCode::from(1)
            },
        }
    }
}
impl<T> From<std::result::Result<T, Error>> for Exit
{
    fn from(result: std::result::Result<T, Error>) -> Exit
    {
        match result
        {
            Ok(_) => Exit::Success,
            Err(e) => Exit::Error(e),
        }
    }
}
#[macro_export]
macro_rules! function_name {
    () => {{
        fn f() {}
        fn type_name_of<T>(_: T) -> &'static str
        {
            std::any::type_name::<T>()
        }
        let name = type_name_of(f);
        let name = name.strip_suffix("::f").unwrap();
        name
    }};
}
#[macro_export]
macro_rules! traceback {
    ($variant:ident, $error:expr ) => {{
        let name = $crate::function_name!();
        $crate::Error::$variant(format!("{} [{}:[{}:{}]]\n", $error, name, file!(), line!()))
    }};
    ($variant:ident, $format:literal, $arg:expr  ) => {{
        $crate::traceback!($variant, format!($format, $arg))
    }};
    ($variant:ident, $format:literal, $( $arg:expr ),* ) => {{
        $crate::traceback!($variant, format!($format, $($arg,)*))
    }};
}

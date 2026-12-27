use core::error::Error as StdError;
use std::env;
use std::fs::File;
use std::io::{BufReader, Cursor, Read, Write};
use std::net::{IpAddr, TcpListener};
use std::path::MAIN_SEPARATOR_STR;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use clap::{ArgAction, Parser, Subcommand};
use iocore::Path;
use rcgen::string::Ia5String;
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, CidrSubnet,
    CustomExtension, DistinguishedName, DnType, DnValue,
    ExtendedKeyUsagePurpose, GeneralSubtree, IsCa, Issuer, KeyIdMethod,
    KeyPair, KeyUsagePurpose, NameConstraints, PublicKeyData, SanType,
    SerialNumber, SignatureAlgorithm, SigningKey,
};
//use rustls_aws_lc_rs::DEFAULT_PROVIDER;
use rustls::Stream;
// use rustls::crypto::Identity;
use rustls::pki_types::pem::PemObject;
// use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ServerConfig, ServerConnection};
// use rustls_pki_types::{pem::PemObject, CertificateDer};
use rustls_pemfile::{Item, read_one};
use rustls_pki_types::CertificateDer;
use sanitation::SString;
use time::OffsetDateTime;
use x509_parser::prelude::{FromDer, X509Certificate};

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::{
    CertGenInputOpts, Error, Exit, Result, days_to_seconds, display_der_file,
    display_pem_file, display_x509_certificate, dn_type_to_string,
    dn_value_to_string, parse_hexadecimal_string_into_bytes,
    parse_offset_datetime_rfc3339, slugify, display_deep_parsed_der_file,
};

#[derive(Parser, Debug, Clone)]
pub struct InfoOptCli
{
    #[arg()]
    cert_pem_path: Path,
}
impl InfoOptCli {}
impl ArgsDispatcher<Error> for InfoOptCli
{
    fn dispatch(&self) -> Result<()>
    {
        // use rustls_pemfile::certs;

        // let f = File::open(&self.cert_pem_path)?;
        // let mut reader = BufReader::new(f);

        let filename = self.cert_pem_path.to_string();
        println!("\x1b[1;38;2;143;211;255mfilename: \x1b[1;38;2;77;155;230m{filename}\x1b[1;38;2;30;188;115m");
        match self
            .cert_pem_path
            .extension()
            .unwrap_or_default()
            .as_str()
        {
            ".pem" =>
            {
                display_pem_file(&self.cert_pem_path)?;
            },
            ".cer" =>
            {
                display_deep_parsed_der_file(&self.cert_pem_path)?;
            },
            _ =>
            {
                display_der_file(&self.cert_pem_path)?;
            }, // Some(".cer")
        }
        Ok(())
    }
}

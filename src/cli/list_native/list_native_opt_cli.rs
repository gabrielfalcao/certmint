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
use rustls_native_certs::load_native_certs;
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
    parse_offset_datetime_rfc3339, slugify,
};

#[derive(Parser, Debug, Clone)]
pub struct ListNativeOptCli {}
impl ListNativeOptCli
{
    pub fn display(&self) -> Result<()>
    {
        // env vars:
        //
        // SSL_CERT_FILE     File containing an arbitrary number of certificates in PEM format.
        // SSL_CERT_DIR      Colon separated list of directories containing certificate files.
        // let mut result = Vec::<X509Certificate>::new();
        let native_result = load_native_certs();
        let mut sorted_list = native_result
            .certs
            .iter()
            .map(|cert| X509Certificate::from_der(&cert))
            .filter(|x| x.is_ok())
            .map(|x| x.unwrap())
            .map(|(_, x)| x)
            .collect::<Vec<X509Certificate>>();
        sorted_list.sort_by_key(|cert| {
            let validity = cert.validity();
            return validity.time_to_expiration();
        });
        sorted_list.reverse();
        for x509 in &sorted_list
        {
            display_x509_certificate(&x509)?;
            // result.push(x509.clone());
        }
        Ok(())
    }
}
impl ArgsDispatcher<Error> for ListNativeOptCli
{
    fn dispatch(&self) -> Result<()>
    {
        self.display()?;
        Ok(())
    }
}

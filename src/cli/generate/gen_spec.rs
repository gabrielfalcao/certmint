use std::net::IpAddr;
use std::path::MAIN_SEPARATOR_STR;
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
use time::OffsetDateTime;

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::{
    CertGenInputOpts, Error, Exit, Result, days_to_seconds, dn_type_to_string,
    dn_value_to_string, parse_hexadecimal_string_into_bytes,
    parse_offset_datetime_rfc3339, slugify,
};

#[derive(Parser, Debug, Clone)]
pub struct GenSpec
{
    #[arg(help = "path to spec file")]
    spec_path: Path,
}
impl GenSpec
{
    pub fn path(&self) -> Result<Path>
    {
        let path = self.spec_path.clone();
        if !path.exists()
        {
            Err(Error::RuntimeError(format!(
                "spec path does not exist: {path}"
            )))
        }
        else
        {
            let path = path.canonicalize().map_err(|error| {
                Error::RuntimeError(format!(
                    "failed to resolve spec path {path}: {error}"
                ))
            })?;
            if !path.is_file()
            {
                Err(Error::RuntimeError(format!(
                    "spec path is not a file: {path}"
                )))
            }
            else
            {
                Ok(path)
            }
        }
    }

    pub fn spec(&self) -> Result<CertGenInputOpts>
    {
        let path = self.path()?;
        let text = path.read()?;
        Ok(serde_json::from_str::<CertGenInputOpts>(&text)
            .or_else(|_| serde_yaml::from_str::<CertGenInputOpts>(&text))?)
    }
}
impl ArgsDispatcher<Error> for GenSpec
{
    fn dispatch(&self) -> Result<()>
    {
        Ok(())
    }
}

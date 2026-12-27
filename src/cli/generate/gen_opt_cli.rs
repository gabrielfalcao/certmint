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
use sanitation::SString;
use time::OffsetDateTime;

use crate::dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};
use crate::{
    CertGenInputOpts, Error, Exit, Result, days_to_seconds, dn_type_to_string,
    dn_value_to_string, parse_hexadecimal_string_into_bytes,
    parse_offset_datetime_rfc3339, slugify,
};

#[derive(Parser, Debug, Clone)]
pub struct GenOptCli
{
    #[arg(
        long = "ca-pem",
        help = "path to .pem file of CA certificate",
        // requires = "issuer_key_path",
        required_unless_present = "self_signed",
    )]
    issuer_pem_path: Option<Path>,

    #[arg(
        long = "ca-key",
        help = "path to .key file of CA certificate",
        // requires = "issuer_pem_path",
        required_unless_present = "self_signed"
    )]
    issuer_key_path: Option<Path>,

    #[arg(
        short = 'o',
        long = "output-filename",
        help = "base filename (without extension) for each output file \
                written to '--output-dir'. Defaults to slugified version of \
                <DOMAIN NAME> passed as positional argument"
    )]
    output_filename_base: Option<String>,

    #[arg(
        short = 'd',
        long = "output-dir",
        help = "directory where to write output files",
        default_value = "."
    )]
    base_output_path: Option<String>,

    #[arg(short, long)]
    force: bool,

    #[clap(flatten)]
    input: CertGenInputOpts,
}
impl GenOptCli
{
    pub fn distinguished_output_filename(
        &self,
        params: &CertificateParams,
    ) -> String
    {
        let name = params
            .distinguished_name
            .iter()
            .map(|(dn_type, dn_value)| {
                let dn_type = slugify(&dn_type_to_string(dn_type));
                let dn_value = slugify(&dn_value_to_string(dn_value));
                format!("{dn_type}-{dn_value}")
            })
            .collect::<String>();
        name
    }

    pub fn output_file_path(&self, params: &CertificateParams) -> Path
    {
        let base_path = if let Some(string) = self.base_output_path.clone()
        {
            let path = Path::new(&string);
            if path.is_dir()
                || !path.exists() && string.contains(MAIN_SEPARATOR_STR)
            {
                path
            }
            else
            {
                return path;
            }
        }
        else
        {
            Path::cwd()
        };
        base_path.join(self.input.domain_slug())
    }

    pub fn read_ca_key(&self) -> Result<KeyPair>
    {
        let ca_key_path = self.issuer_key_path.clone().ok_or_else(|| {
            Error::RuntimeError(format!("--ca-key not provided"))
        })?;
        if !ca_key_path.exists()
        {
            return Err(Error::RuntimeError(format!(
                "--ca-key file does not exist: {ca_key_path}",
            )));
        }
        if !ca_key_path.try_canonicalize().is_file()
        {
            return Err(Error::RuntimeError(format!(
                "--ca-key path is not a file: {ca_key_path}",
            )));
        }
        let pem_bytes = ca_key_path.read_bytes().map_err(|error| {
            Error::RuntimeError(format!(
                "--ca-key cannot read file {ca_key_path}: {error}",
            ))
        })?;
        let pem_string = SString::new(&pem_bytes).safe()?;
        Ok(KeyPair::from_pem(&pem_string)?)
    }

    pub fn issuer<'c>(&self) -> Result<(Issuer<'c, KeyPair>, KeyPair)>
    {
        let ca_pem_path = self.issuer_pem_path.clone().ok_or_else(|| {
            Error::RuntimeError(format!("--ca-pem not provided"))
        })?;
        if !ca_pem_path.exists()
        {
            return Err(Error::RuntimeError(format!(
                "--ca-pem file does not exist: {ca_pem_path}",
            )));
        }
        if !ca_pem_path.try_canonicalize().is_file()
        {
            return Err(Error::RuntimeError(format!(
                "--ca-pem path is not a file: {ca_pem_path}",
            )));
        }
        let pem_string = ca_pem_path.read().map_err(|error| {
            Error::RuntimeError(format!(
                "--ca-pem cannot read file {ca_pem_path}: {error}",
            ))
        })?;
        let issuer =
            Issuer::from_ca_cert_pem(pem_string.as_str(), self.read_ca_key()?)?;
        Ok((issuer, self.read_ca_key()?))
    }

    pub fn generate_certificate(
        &self,
        cert_params: &CertificateParams,
        key_pair: &KeyPair,
    ) -> Result<Certificate>
    {
        let certificate = if self.input.self_signed
        {
            cert_params.self_signed(key_pair)?
        }
        else
        {
            let (issuer, issuer_key_pair) = self.issuer()?;
            cert_params.signed_by(&issuer_key_pair, &issuer)?
        };
        Ok(certificate)
    }
}
impl ArgsDispatcher<Error> for GenOptCli
{
    fn dispatch(&self) -> Result<()>
    {
        let cert_params = self.input.cert_params()?;

        let key_pair = self.input.generate_key_pair()?;
        let certificate = self.generate_certificate(&cert_params, &key_pair)?;
        let public_key_pem_path = self
            .output_file_path(&cert_params)
            .with_extension(".public.key");
        let key_pair_pem_path = self
            .output_file_path(&cert_params)
            .with_extension(".keypair.pem");
        let base_output_path = self
            .output_file_path(&cert_params)
            .with_extension(".pem");

        let cert_type = if self.input.server_auth
        {
            "server"
        }
        else if self.input.client_auth
        {
            "client"
        }
        else
        {
            "any"
        };
        let cert_signed_type = if self.input.self_signed
        {
            "self-signed"
        }
        else
        {
            "ca-signed"
        };
        for path in [
            &key_pair_pem_path,
            &public_key_pem_path,
            &base_output_path,
        ]
        {
            if path.exists() && !self.force
            {
                eprintln!("{path} already exists");
                std::process::exit(1);
            }
        }

        base_output_path
            .write(&certificate.pem().as_bytes())
            .map(|path| {
                let path = path.collapse();
                println!(
                    "\x1b[1;38;2;245;136;37mwrote \
                     \x1b[1;38;2;255;196;102m{cert_signed_type} \
                     \x1b[1;38;2;255;196;102m{cert_type} \
                     \x1b[1;38;2;245;136;37mcertificate \
                     \x1b[1;38;2;245;136;37mto \
                     \x1b[1;38;2;255;249;145m{path}\x1b[0m"
                );
            })
            .map_err(|error| {
                Error::RuntimeError(format!(
                    "failed to write certificate to {base_output_path}: \
                     {error}"
                ))
            })?;

        let key_pair_pem =
            SString::new(key_pair.serialize_pem().as_bytes()).safe()?;
        key_pair_pem_path
            .write(key_pair_pem.as_bytes())
            .map(|path| {
                let path = path.collapse();
                println!(
                    "\x1b[1;38;2;204;40;57mwrote \
                     \x1b[1;38;2;252;85;96m{cert_signed_type} \
                     \x1b[1;38;2;249;152;155m{cert_type} \
                     \x1b[1;38;2;204;40;57mkey pair to \
                     \x1b[1;38;2;249;200;197m{path}\x1b[0m"
                );
            })
            .map_err(|error| {
                Error::RuntimeError(format!(
                    "failed to write certificate public key to \
                     {public_key_pem_path}: {error}"
                ))
            })?;

        eprintln!(
            "\x1b[1;38;2;95;175;98mre-reading key pair from \
             \x1b[1;38;2;200;242;152m{key_pair_pem_path}\x1b[0m"
        );
        let pem_string = key_pair_pem_path.read()?;
        let pair_copy = KeyPair::from_pem(&pem_string)?;

        let public_key_pem =
            SString::new(key_pair.public_key_pem().as_bytes()).safe()?;
        public_key_pem_path
            .write(public_key_pem.as_bytes())
            .map(|path| {
                let path = path.collapse();
                println!(
                    "\x1b[1;38;2;245;136;37mwrote \
                     \x1b[1;38;2;255;196;102m{cert_signed_type} \
                     \x1b[1;38;2;255;196;102m{cert_type} \
                     \x1b[1;38;2;245;136;37mpublic key \
                     \x1b[1;38;2;245;136;37mto \
                     \x1b[1;38;2;255;249;145m{path}\x1b[0m"
                );
            })
            .map_err(|error| {
                Error::RuntimeError(format!(
                    "failed to write certificate public key to \
                     {public_key_pem_path}: {error}"
                ))
            })?;
        self.input
            .save(
                &self
                    .output_file_path(&cert_params)
                    .with_extension(".spec.yaml"),
            )
            .map(|path| {
                let path = path.collapse();
                println!(
                    "\x1b[1;38;2;26;83;84mwrote \
                     \x1b[1;38;2;32;124;118mcertgen spec \
                     \x1b[1;38;2;26;83;84mto \
                     \x1b[1;38;2;110;229;189m{path}\x1b[0m"
                );
            })?;

        Ok(())
    }
}

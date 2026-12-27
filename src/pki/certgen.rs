use std::net::IpAddr;
use std::path::MAIN_SEPARATOR_STR;
use std::time::Duration;

use chrono::{DateTime, Utc};
use clap::{ArgAction, Parser, Subcommand};
use hex::FromHex;
use iocore::Path;
use rcgen::string::Ia5String;
use rcgen::{
    BasicConstraints, Certificate, CertificateParams, CidrSubnet,
    CustomExtension, DistinguishedName, DnType, DnValue,
    ExtendedKeyUsagePurpose, GeneralSubtree, IsCa, Issuer, KeyIdMethod,
    KeyPair, KeyUsagePurpose, NameConstraints, PublicKeyData, SanType,
    SerialNumber, SignatureAlgorithm, SigningKey,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::{
    days_to_seconds, dn_type_to_string, dn_value_to_string,
    parse_hexadecimal_string_into_bytes, parse_offset_datetime_rfc3339,
    slugify, Error, Exit, Result,
};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificateParamsSerde {
    // TODO
    // alt_name_dns
    // is_ca
    // crl_distribution_points
    // distinguished_name
    // custom_extensions
    // key_usages
    // extended_key_usages
    // key_identifier_method
    // name_constraints
    // not_after
    // not_before
    // serial_number
    // subject_alt_names
    // use_authority_key_identifier_extension
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPairOut
{
    private: Vec<u8>,
    public: Vec<u8>,
}

impl KeyPairOut
{
    pub fn from_key_pair(key_pair: &KeyPair) -> KeyPairOut
    {
        KeyPairOut {
            private: Vec::<u8>::new(),
            public: Vec::<u8>::new(),
        }
    }
}

fn hexadecimal_value(input: &str) -> std::result::Result<Vec<u8>, String>
{
    let value: Vec<u8> = Vec::<u8>::from_hex(input.replace(":", ""))
        .map_err(|error| error.to_string())
        .map_err(|error| {
            format!("invalid hexadecimal value {input:#?}: {error}")
        })?;
    Ok(value)
}

#[derive(Parser, Debug, Clone, Serialize, Deserialize)]
pub struct CertGenInputOpts
{
    #[arg(help = "domain name")]
    pub(crate) domain_name: String,
    #[arg(
        long,
        help = "ip address"
    )]
    pub(crate) alt_name_ip: Vec<IpAddr>,
    #[arg(long)]
    pub(crate) alt_name_dns: Vec<String>,
    #[arg(long)]
    pub(crate) alt_name_uri: Vec<String>,
    #[arg(long)]
    pub(crate) alt_name_rfc822: Vec<String>,
    #[arg(
        short = 'C',
        long = "ca",
        help = "certificate authority"
    )]
    pub(crate) is_ca: bool,
    #[arg(long, help = "explicit CA: FALSE", conflicts_with_all=["is_ca"], requires="self_signed")]
    pub(crate) no_ca: bool,
    #[arg(long, required_unless_present = "issuer_pem_path", conflicts_with_all=["issuer_key_path", "issuer_pem_path"], help = "do not use a certificate authority")]
    pub(crate) self_signed: bool,
    #[arg(
        long,
        required = true
    )]
    pub(crate) organization_name: Option<String>, // DnType::OrganizationName
    #[arg(
        long,
        required = true
    )]
    pub(crate) common_name: Option<String>, // DnType::CommonName
    #[arg(
        long,
        required = true
    )]
    pub(crate) country_name: Option<String>, // DnType::CountryName
    #[arg(
        long,
        required = true
    )]
    pub(crate) locality_name: Option<String>, // DnType::LocalityName
    #[arg(
        long,
        required = true
    )]
    pub(crate) state_or_province_name: Option<String>, // DnType::StateOrProvinceName
    #[arg(long)]
    pub(crate) organizational_unit_name: Option<String>, // DnType::OrganizationalUnitName
    #[arg(short, long, conflicts_with_all=["client_auth"], required_unless_present = "client_auth")]
    pub(crate) server_auth: bool,
    #[arg(short, long, conflicts_with_all=["server_auth"], required_unless_present = "server_auth")]
    pub(crate) client_auth: bool,
    #[arg(long, value_parser = parse_hexadecimal_string_into_bytes, action= ArgAction::Set)]
    pub(crate) key_identifier_method_pre_specified: Vec<u8>,
    #[arg(
        long,
        default_value = "1460",
        conflicts_with_all=["expire_at"],
        help="certificate expiration in days",
    )]
    pub(crate) not_after_days: Option<u64>,
    #[arg(
        long,
        conflicts_with_all=["not_after_days"],
        help = "certificate expiration date in RFC-3339 format",
        value_parser = parse_offset_datetime_rfc3339,
        // required_unless_present="not_after_days",
    )]
    pub(crate) expire_at: Option<OffsetDateTime>,

    // #[arg(long, value_parser = parse_serial_number)]
    // pub(crate) serial_number: Option<SerialNumber>, // SerialNumber
    #[arg(long, action= ArgAction::Set)]
    pub(crate) serial_number: String,

    #[arg(long = "use-authority-key-id")]
    pub(crate) use_authority_key_identifier_extension: bool,

    #[arg(
        long,
        help = "maximum number of intermediate certs for ca certificate",
        requires = "is_ca"
    )]
    pub(crate) ca_constrained_to_intermediate: Option<u8>,
}

impl CertGenInputOpts
{
    pub fn domain_slug(&self) -> String
    {
        slugify(&self.domain_name)
    }

    pub fn serial_number(&self) -> Result<Option<SerialNumber>>
    {
        let serial_number: Vec<u8> =
            Vec::<u8>::from_hex(self.serial_number.replace(":", ""))?;

        Ok(Some(SerialNumber::from_slice(&serial_number)))
    }

    pub fn distinguished_name(&self) -> DistinguishedName
    {
        let mut dn = DistinguishedName::new();
        if let Some(organization_name) = self.organization_name.clone()
        {
            dn.push(DnType::OrganizationName, organization_name.as_str());
        }
        if let Some(common_name) = self.common_name.clone()
        {
            dn.push(DnType::CommonName, common_name.as_str());
        }
        if let Some(country_name) = self.country_name.clone()
        {
            dn.push(DnType::CountryName, country_name.as_str());
        }
        if let Some(locality_name) = self.locality_name.clone()
        {
            dn.push(DnType::LocalityName, locality_name.as_str());
        }
        if let Some(state_or_province_name) =
            self.state_or_province_name.clone()
        {
            dn.push(
                DnType::StateOrProvinceName,
                state_or_province_name.as_str(),
            );
        }
        if let Some(organizational_unit_name) =
            self.organizational_unit_name.clone()
        {
            dn.push(
                DnType::OrganizationalUnitName,
                organizational_unit_name.as_str(),
            );
        }
        dn
    }

    pub fn key_usages(&self) -> Vec<KeyUsagePurpose>
    {
        [
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::ContentCommitment,
            KeyUsagePurpose::KeyEncipherment,
            KeyUsagePurpose::DataEncipherment,
            KeyUsagePurpose::KeyAgreement,
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::CrlSign,
            // KeyUsagePurpose::EncipherOnly,
            // KeyUsagePurpose::DecipherOnly,
        ]
        .to_vec()
    }

    pub fn extended_key_usages(&self) -> Vec<ExtendedKeyUsagePurpose>
    {
        let mut usages = Vec::<ExtendedKeyUsagePurpose>::new();
        usages.push(
            if self.server_auth
            {
                ExtendedKeyUsagePurpose::ServerAuth
            }
            else if self.client_auth
            {
                ExtendedKeyUsagePurpose::ClientAuth
            }
            else
            {
                ExtendedKeyUsagePurpose::Any
            },
        );
        usages.push(ExtendedKeyUsagePurpose::CodeSigning);
        usages.push(ExtendedKeyUsagePurpose::EmailProtection);
        usages.push(ExtendedKeyUsagePurpose::TimeStamping);
        usages.push(ExtendedKeyUsagePurpose::OcspSigning);
        usages
    }

    pub fn key_identifier_method(&self) -> KeyIdMethod
    {
        if self.key_identifier_method_pre_specified.len() > 0
        {
            KeyIdMethod::PreSpecified(
                self.key_identifier_method_pre_specified.to_vec(),
            )
        }
        else
        {
            // Sha256,
            // Sha384,
            // Sha512,
            KeyIdMethod::Sha512
        }
    }

    pub fn name_constraints(&self) -> Option<NameConstraints>
    {
        let permitted_subtrees = Vec::<GeneralSubtree>::new();
        let excluded_subtrees = Vec::<GeneralSubtree>::new();
        // permitted_subtrees.push(GeneralSubtree::Rfc822Name(email_address));
        // permitted_subtrees.push(GeneralSubtree::DnsName(dns_name));
        // permitted_subtrees.push(GeneralSubtree::DirectoryName(distinguished_name));
        // permitted_subtrees.push(GeneralSubtree::IpAddress({/* The "192.0.2.0/24" example from*//* https://tools.ietf.org/html/rfc5280#page-42*/let addr = IpAddr::from_str("192.0.2.0").unwrap();let subnet = CidrSubnet::from_addr_prefix(addr, 24);subnet}));
        if permitted_subtrees.len() > 0 || excluded_subtrees.len() > 0
        {
            Some(NameConstraints {
                permitted_subtrees,
                excluded_subtrees,
            })
        }
        else
        {
            None
        }
    }

    pub fn not_before(&self) -> Result<OffsetDateTime>
    {
        Ok(OffsetDateTime::from_unix_timestamp(
            Utc::now().timestamp(),
        )?)
    }

    pub fn not_after_days(&self) -> Result<Duration>
    {
        Ok(Duration::from_secs(days_to_seconds(
            self.not_after_days.clone().ok_or_else(|| {
                Error::TimeError(format!("missing argument --not-after-days"))
            })?,
        )))
    }

    pub fn not_after(&self) -> Result<OffsetDateTime>
    {
        self.expire_at
            .clone()
            .map(|odt| Ok(odt))
            .unwrap_or_else(|| match self.not_after_days()
            {
                Ok(duration) => Ok(OffsetDateTime::from_unix_timestamp(
                    (Utc::now() + duration).timestamp(),
                )?),
                Err(error) => Err(Error::CommandLineError(format!(
                    "missing argument --expire at, {error}"
                ))),
            })
    }

    pub fn subject_alt_names(&self) -> Result<Vec<SanType>>
    {
        let mut san = Vec::<SanType>::new();
        for dns_name in self.alt_name_dns.iter()
        {
            san.push(SanType::DnsName(Ia5String::try_from(dns_name.as_str())?));
        }
        for dns_name in self.alt_name_uri.iter()
        {
            san.push(SanType::URI(Ia5String::try_from(dns_name.as_str())?));
        }
        for dns_name in self.alt_name_rfc822.iter()
        {
            san.push(SanType::Rfc822Name(Ia5String::try_from(
                dns_name.as_str(),
            )?));
        }
        for ip_addr in self.alt_name_ip.clone()
        {
            san.push(SanType::IpAddress(ip_addr));
        }
        Ok(san)
    }

    pub fn custom_extensions(&self) -> Vec<CustomExtension>
    {
        Vec::new()
    }

    pub fn is_ca(&self) -> IsCa
    {
        if self.no_ca
        {
            IsCa::ExplicitNoCa
        }
        else if self.self_signed
        {
            IsCa::NoCa
        }
        else if let Some(ca_constrained_to_intermediate) =
            self.ca_constrained_to_intermediate.clone()
        {
            IsCa::Ca(BasicConstraints::Constrained(
                ca_constrained_to_intermediate,
            ))
        }
        else
        {
            IsCa::Ca(BasicConstraints::Unconstrained)
        }
    }

    pub fn cert_params(&self) -> Result<CertificateParams>
    {
        let mut cert_params =
            CertificateParams::new(self.alt_name_dns.clone())?;
        cert_params.is_ca = self.is_ca();
        cert_params.crl_distribution_points = Vec::new();
        cert_params.distinguished_name = self.distinguished_name();
        cert_params.custom_extensions = self.custom_extensions();
        cert_params.key_usages = self.key_usages();
        cert_params.extended_key_usages = self.extended_key_usages();
        cert_params.key_identifier_method = self.key_identifier_method();
        cert_params.name_constraints = self.name_constraints();
        cert_params.not_after = self.not_after()?;
        cert_params.not_before = self.not_before()?;

        // cert_params.serial_number = self
        //     .serial_number
        //     .clone()
        //     .map(|bytes| SerialNumber::from_slice(&bytes));

        cert_params.serial_number = self.serial_number()?;

        cert_params.subject_alt_names = self.subject_alt_names()?;
        cert_params.use_authority_key_identifier_extension =
            self.use_authority_key_identifier_extension;
        Ok(cert_params)
    }

    pub fn signature_algorithm(&self) -> &'static SignatureAlgorithm
    {
        // rcgen::PKCS_ECDSA_P256_SHA256
        // rcgen::PKCS_ECDSA_P384_SHA384
        // rcgen::PKCS_ED25519
        // rcgen::PKCS_RSA_SHA256
        // rcgen::PKCS_RSA_SHA384
        // rcgen::PKCS_RSA_SHA512
        &rcgen::PKCS_ECDSA_P256_SHA256
    }

    pub fn generate_key_pair(&self) -> Result<KeyPair>
    {
        Ok(KeyPair::generate_for(self.signature_algorithm())?)
    }
}

impl CertGenInputOpts
{
    pub fn generate(
        &self,
        issuer: Option<(Issuer<KeyPair>, KeyPair)>,
    ) -> Result<CertGenOutput>
    {
        let cert_params = self.cert_params()?;
        let key_pair = self.generate_key_pair()?;
        let certificate = match issuer
        {
            Some((issuer, issuer_key_pair)) =>
                cert_params.signed_by(&issuer_key_pair, &issuer)?,
            None => cert_params.self_signed(&key_pair)?,
        };
        Ok(CertGenOutput {
            cert_params,
            key_pair: KeyPairOut::from_key_pair(&key_pair),
            certificate,
        })
    }

    pub fn save(&self, path: &Path) -> Result<Path>
    {
        let data = serde_yaml::to_string(&self).map_err(|error| {
            Error::SaveError(format!(
                "could not serialize certificate generation params: {error}"
            ))
        })?;
        let output_path = path.write(data.as_bytes()).map_err(|error| {
            let path = path.to_string();
            Error::SaveError(format!(
                "could not write certificate generation params to {path:#?}: \
                 {error}"
            ))
        })?;
        Ok(output_path.try_canonicalize())
    }

    pub fn load(path: &Path) -> Result<CertGenInputOpts>
    {
        let yaml = path.read().map_err(|error| {
            let path = path.try_canonicalize().to_string();
            Error::SaveError(format!(
                "could not read certificate generation params from {path:#?}: \
                 {error}"
            ))
        })?;
        Ok(serde_yaml::from_str::<CertGenInputOpts>(&yaml)?)
    }
}

#[derive(Clone, Debug)]
pub struct CertGenOutput
{
    cert_params: CertificateParams,
    key_pair: KeyPairOut,
    certificate: Certificate,
}

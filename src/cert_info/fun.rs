use std::io::Cursor;

use chrono::{DateTime, TimeDelta, Utc};
use iocore::Path;
use rustls_pemfile::{read_one, Item};
use rustls_pki_types::CertificateDer;
use serde_yaml::{Mapping, Value};
use x509_parser::asn1_rs::{Any, Err, Error as Asn1Error};
use x509_parser::certificate::X509CertificateParser;
use x509_parser::extensions::{
    AuthorityInfoAccess, AuthorityKeyIdentifier, BasicConstraints,
    CRLDistributionPoint, CRLDistributionPoints, CertificatePolicies,
    DigitallySigned, DistributionPointName, ExtendedKeyUsage, GeneralName,
    InhibitAnyPolicy, IssuerAlternativeName, IssuingDistributionPoint,
    KeyIdentifier, KeyUsage, NSCertType, NameConstraints, ParsedExtension,
    PolicyConstraints, PolicyMappings, SignedCertificateTimestamp,
    SubjectAlternativeName, SubjectInfoAccess,
};
use x509_parser::nom::Parser;
use x509_parser::num_bigint::BigUint;
use x509_parser::prelude::{FromDer, X509Certificate};
use x509_parser::public_key::PublicKey;
use x509_parser::time::ASN1Time;
use x509_parser::x509::{AttributeTypeAndValue, ReasonCode};

use crate::Result;

pub fn digitally_signed_to_mapping<'a>(
    signature: &'a DigitallySigned<'a>,
) -> Mapping
{
    let mut result = Mapping::new();
    result.insert(
        Value::String("hash_alg_id".to_string()),
        Value::String(signature.hash_alg_id.to_string()),
    );
    result.insert(
        Value::String("sign_alg_id".to_string()),
        Value::String(signature.sign_alg_id.to_string()),
    );
    result.insert(
        Value::String("data".to_string()),
        Value::String(hex::encode(&signature.data.to_vec())),
    );
    result
}
pub fn signed_certificate_timestamp_to_map(
    signed_timestamp: &SignedCertificateTimestamp,
) -> Mapping
{
    let mut result = Mapping::new();
    let version = signed_timestamp.version.clone(); // CtVersion,
    let id = signed_timestamp.id.clone(); // CtLogID<'a>,
    let timestamp = signed_timestamp.timestamp as i64; // u64,
    let extensions = signed_timestamp.extensions.clone(); // CtExtensions<'a>,
    let signature = signed_timestamp.signature.clone(); // DigitallySigned<'a>,
    result.insert(
        Value::String("version".to_string()),
        Value::Number(version.0.into()),
    );
    result.insert(
        Value::String("id".to_string()),
        Value::String(hex::encode(&id.key_id)),
    );
    result.insert(
        Value::String("timestamp".to_string()),
        Value::String(
            DateTime::from_timestamp(timestamp, 0)
                .unwrap()
                .to_string(),
        ),
    );
    result.insert(
        Value::String("extensions".to_string()),
        Value::String(hex::encode(extensions.0)),
    );
    result.insert(
        Value::String("signature".to_string()), //x509_parser::extensions::DigitallySigned
        Value::Mapping(digitally_signed_to_mapping(&signature)),
    );
    result
}
pub fn distribution_point_name_to_strings<'a>(
    distribution_point: DistributionPointName<'a>,
) -> Vec<String>
{
    let mut result = Vec::<String>::new();
    match distribution_point
    {
        DistributionPointName::FullName(general_names) =>
        {
            //(Vec<GeneralName<'a>>),
            for general_name in general_names.iter()
            {
                result.push(format!(
                    "general_name: {}",
                    general_name_to_string(&general_name)
                ))
            }
        },

        DistributionPointName::NameRelativeToCRLIssuer(name_relative) =>
        {
            // (RelativeDistinguishedName<'a>)
            for name in iter_attributes_to_strings(name_relative.iter())
            {
                result.push(format!("attribute_type_and_value: {name}"));
            }
        },
    }
    result
}
pub fn any_to_string<'a>(any: &Any<'a>) -> String
{
    any.as_any_string()
        .map(|s| s.to_string())
        .unwrap_or_else(|_| hex::encode(any.as_bytes()))
}
pub fn general_name_to_string(general_name: &GeneralName) -> String
{
    let result = match general_name
    {
        GeneralName::OtherName(oid, bytes) =>
        {
            format!(
                "other_name[{}]: {}",
                hex::encode(oid.as_bytes()),
                hex::encode(bytes)
            ) // Oid<'a>, &'a [u8]
        },
        GeneralName::RFC822Name(string) =>
        {
            format!("rfc822_name: {string}") // &'a str
        },
        GeneralName::DNSName(string) =>
        {
            format!("dns_name: {string}") // &'a str
        },
        GeneralName::X400Address(any) =>
        {
            format!("x400_address: {}", any_to_string(any)) // Any<'a>
        },
        GeneralName::DirectoryName(x509_name) =>
        {
            format!("directory_name: {:#?}", x509_name) // X509Name<'a>
        },
        GeneralName::EDIPartyName(any) =>
        {
            format!("edi_party_name: {}", any_to_string(any)) // Any<'a>
        },
        GeneralName::URI(string) =>
        {
            format!("uri: {string}") // &'a str
        },
        GeneralName::IPAddress(bytes) =>
        {
            format!(
                "ip_address: {}",
                bytes
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<String>>()
                    .join(".")
            )
        },
        GeneralName::RegisteredID(oid) =>
        {
            format!("registered_id: {}", hex::encode(oid.as_bytes())) // Oid<'a>
        },
        GeneralName::Invalid(tag, bytes) =>
        {
            format!("invalid (tag: {tag}): {}", hex::encode(bytes)) // Tag, &'a [u8]
        },
    };
    result
}
pub fn iter_attributes_to_strings<
    'a,
    T: Iterator<Item = &'a AttributeTypeAndValue<'a>>,
>(
    value: T,
) -> Vec<String>
{
    let result = value
        .map(|name| name.as_str())
        .filter(|as_str| as_str.is_ok())
        .map(|as_str| as_str.unwrap().to_string())
        .collect::<Vec<String>>();
    result
}
pub fn display_deep_parsed_der_file(path: &Path) -> Result<()>
{
    let der_bytes = path.read_bytes()?;
    let mut parser =
        X509CertificateParser::new().with_deep_parse_extensions(true);
    let (_unknown, cert) = parser.parse(&der_bytes)?;
    let is_ca = cert.is_ca();
    let issuer = cert.issuer();
    let public_key = cert.public_key();
    // let public_key_algorithm = public_key.algorithm.algorithm.to_string();
    let public_key_bytes = hex::encode(&public_key.subject_public_key.data);
    let issuer_common_names =
        iter_attributes_to_strings(issuer.iter_common_name());
    let issuer_countries = iter_attributes_to_strings(issuer.iter_country());
    let issuer_emails = iter_attributes_to_strings(issuer.iter_email());
    let issuer_state_or_provinces =
        iter_attributes_to_strings(issuer.iter_state_or_province());
    let issuer_localities = iter_attributes_to_strings(issuer.iter_locality());
    let issuer_organizations =
        iter_attributes_to_strings(issuer.iter_organization());
    let issuer_organizational_units =
        iter_attributes_to_strings(issuer.iter_organizational_unit());
    let issuer_rdns = issuer
        .iter_rdn()
        .map(|attrs| iter_attributes_to_strings(attrs.iter()))
        .collect::<Vec<Vec<String>>>();
    for common_name in issuer_common_names.iter()
    {
        println!("common_name: {common_name}");
    }
    for country in issuer_countries.iter()
    {
        println!("country: {country}");
    }
    for locality in issuer_localities.iter()
    {
        println!("locality: {locality}");
    }
    for organization in issuer_organizations.iter()
    {
        println!("organization: {organization}");
    }
    for organizational_unit in issuer_organizational_units.iter()
    {
        println!("organizational_unit: {organizational_unit}");
    }
    for state_or_province in issuer_state_or_provinces.iter()
    {
        println!("state_or_province: {state_or_province}");
    }
    for email in issuer_emails.iter()
    {
        println!("email: {email}");
    }
    println!("is_ca: {is_ca}");
    for rdns in issuer_rdns.iter()
    {
        for rdn in rdns.iter()
        {
            println!("rdn: {rdn}");
        }
    }
    println!("extensions:");
    for extension in cert.iter_extensions()
    {
        let parsed = extension.parsed_extension();
        match parsed
        {
            ParsedExtension::AuthorityKeyIdentifier(value) =>
            {
                let key_identifier = value
                    .key_identifier
                    .clone()
                    .map(|value| hex::encode(value.0))
                    .unwrap_or_default();
                let authority_cert_issuer = value
                    .authority_cert_issuer
                    .iter()
                    .map(|value| {
                        value
                            .iter()
                            .map(|general_name| format!("{general_name:#?}"))
                            .collect::<Vec<String>>()
                    })
                    .collect::<Vec<Vec<String>>>();

                let authority_cert_serial = value
                    .authority_cert_serial
                    .map(|bytes| hex::encode(bytes))
                    .unwrap_or_default();
                println!("extension/key_identifier/bytes: {key_identifier}");
                println!("extension/key_identifier/issuers:");
                for issuers in authority_cert_issuer.iter()
                {
                    for issuer in issuers.iter()
                    {
                        println!("\t{issuer}");
                    }
                }
                println!(
                    "extension/key_identifier/serial: {authority_cert_serial}"
                );
            },
            ParsedExtension::SubjectKeyIdentifier(value) =>
            {
                println!(
                    "extension/subject_key_identifier: {}",
                    hex::encode(value.0)
                );
                // SubjectKeyIdentifier
            },
            ParsedExtension::KeyUsage(value) =>
            {
                let digital_signature = value.digital_signature();
                let non_repudiation = value.non_repudiation();
                let key_encipherment = value.key_encipherment();
                let data_encipherment = value.data_encipherment();
                let key_agreement = value.key_agreement();
                let key_cert_sign = value.key_cert_sign();
                let crl_sign = value.crl_sign();
                let encipher_only = value.encipher_only();
                let decipher_only = value.decipher_only();
                let key_usages = vec![
                    format!("digital_signature: {digital_signature}"),
                    format!("non_repudiation: {non_repudiation}"),
                    format!("key_encipherment: {key_encipherment}"),
                    format!("data_encipherment: {data_encipherment}"),
                    format!("key_agreement: {key_agreement}"),
                    format!("key_cert_sign: {key_cert_sign}"),
                    format!("crl_sign: {crl_sign}"),
                    format!("encipher_only: {encipher_only}"),
                    format!("decipher_only: {decipher_only}"),
                ];
                println!("extension/key_usage: {}", key_usages.join("\n\t"));

                // KeyUsage
            },
            ParsedExtension::CertificatePolicies(value) =>
            {
                for policy_info in value.iter()
                {
                    let policy_id =
                        hex::encode(policy_info.policy_id.as_bytes());
                    println!("policy: {policy_id}");
                    if let Some(qualifiers) = &policy_info.policy_qualifiers
                    {
                        for qualifier in qualifiers.iter()
                        {
                            let oid = hex::encode(
                                qualifier.policy_qualifier_id.as_bytes(),
                            );
                            let qualifier = hex::encode(qualifier.qualifier);
                            println!("\tqualifier {oid}: {qualifier}");
                        }
                    }
                }
            },
            ParsedExtension::PolicyMappings(value) =>
            {
                println!("policy_mappings:");
                for mapping in value.mappings.iter()
                {
                    let issuer_domain_policy =
                        hex::encode(mapping.issuer_domain_policy.as_bytes());
                    let subject_domain_policy =
                        hex::encode(mapping.subject_domain_policy.as_bytes());
                    println!("\tissuer_domain_policy: {issuer_domain_policy}");
                    println!(
                        "\tsubject_domain_policy: {subject_domain_policy}"
                    );
                }
            },
            ParsedExtension::SubjectAlternativeName(value) =>
            {
                println!("subject_alternative_names:");
                for general_name in value.general_names.iter()
                {
                    println!("{}", general_name_to_string(general_name))
                }

                // SubjectAlternativeName
            },
            ParsedExtension::IssuerAlternativeName(value) =>
            {
                println!("issuer_alternative_names:");
                for general_name in value.general_names.iter()
                {
                    println!("{}", general_name_to_string(general_name))
                }

                // IssuerAlternativeName
            },
            ParsedExtension::BasicConstraints(value) =>
            {
                println!("basic_constraints:");
                println!("\tca: {}", value.ca);
                println!(
                    "\tpath_len_constraint: {}",
                    value.path_len_constraint.unwrap_or_default()
                );
                // BasicConstraints
            },
            ParsedExtension::NameConstraints(value) =>
            {
                let permitted_subtrees = value
                    .permitted_subtrees
                    .clone()
                    .unwrap_or_default(); // Option<Vec<GeneralSubtree<'a>>>,
                let excluded_subtrees = value
                    .excluded_subtrees
                    .clone()
                    .unwrap_or_default(); // Option<Vec<GeneralSubtree<'a>>>,
                println!("name_constraints:");
                for subtree in permitted_subtrees.iter()
                {
                    println!("{}", general_name_to_string(&subtree.base));
                }
                for subtree in excluded_subtrees.iter()
                {
                    println!("{}", general_name_to_string(&subtree.base));
                }

                // NameConstraints
            },
            ParsedExtension::PolicyConstraints(value) =>
            {
                println!("policy_constraints:");
                let require_explicit_policy =
                    value.require_explicit_policy.unwrap_or_default(); // Option<u32>,
                let inhibit_policy_mapping =
                    value.inhibit_policy_mapping.unwrap_or_default(); // Option<u32>,

                println!(
                    "\trequire_explicit_policy: {}",
                    value.require_explicit_policy.unwrap_or_default()
                ); // Option<u32>,
                println!(
                    "\tinhibit_policy_mapping: {}",
                    value.inhibit_policy_mapping.unwrap_or_default()
                ); // Option<u32>,

                // PolicyConstraints
            },
            ParsedExtension::ExtendedKeyUsage(value) =>
            {
                let any = &value.any; // bool,
                let server_auth = &value.server_auth; // bool,
                let client_auth = &value.client_auth; // bool,
                let code_signing = &value.code_signing; // bool,
                let email_protection = &value.email_protection; // bool,
                let time_stamping = &value.time_stamping; // bool,
                let ocsp_signing = &value.ocsp_signing; // bool,
                let other = &value.other; // Vec<Oid<'a>>,

                println!("\tany: {}", any); // bool,
                println!("\tserver_auth: {}", server_auth); // bool,
                println!("\tclient_auth: {}", client_auth); // bool,
                println!("\tcode_signing: {}", code_signing); // bool,
                println!("\temail_protection: {}", email_protection); // bool,
                println!("\ttime_stamping: {}", time_stamping); // bool,
                println!("\tocsp_signing: {}", ocsp_signing); // bool,
                println!(
                    "\tother: {}",
                    other
                        .iter()
                        .map(|oid| hex::encode(oid.as_bytes()))
                        .collect::<Vec<String>>()
                        .join(", ")
                ); // Vec<Oid<'a>>,

                // ExtendedKeyUsage
            },
            ParsedExtension::CRLDistributionPoints(value) =>
            {
                for point in value.points.clone()
                {
                    let distribution_point = point.distribution_point.clone(); // Option<DistributionPointName<'a>>,
                                                                               // let reasons = value.reasons.clone(); // Option<ReasonFlags>,
                    let crl_issuer =
                        point.crl_issuer.clone().unwrap_or_default(); // Option<Vec<GeneralName<'a>>>,
                    println!("crl_distribution_points:");
                    if let Some(distribution_point) = distribution_point
                    {
                        for name in distribution_point_name_to_strings(
                            distribution_point,
                        )
                        {
                            println!("\t{name}");
                        }
                    }
                    if let Some(reasons) = point.reasons.clone()
                    {
                        println!("\treason_flags: {reasons}");
                    }
                    println!("\tcrl_issuer:");
                    for general_name in crl_issuer.iter()
                    {
                        println!(
                            "\t\t{}:",
                            general_name_to_string(general_name)
                        );
                    }
                }
                // CRLDistributionPoints
            },
            ParsedExtension::InhibitAnyPolicy(value) =>
            {
                // InhibitAnyPolicy
                println!("inhibit_any_policy");
                println!("\tskip_certs: {}", value.skip_certs);
            },
            ParsedExtension::AuthorityInfoAccess(value) =>
            {
                println!("authority_info_access:");
                println!("\taccess_descriptions:");
                for access_description in value.accessdescs.iter()
                {
                    let access_method = hex::encode(
                        access_description.access_method.as_bytes(),
                    ); // Oid<'a>,
                    let access_location = general_name_to_string(
                        &access_description.access_location,
                    ); // GeneralName<'a>,
                    println!("\t\taccess_method: {access_method}");
                    println!("\t\taccess_location: {access_location}");
                }
                // AuthorityInfoAccess
            },
            ParsedExtension::SubjectInfoAccess(value) =>
            {
                println!("subject_info_access:");
                println!("\taccess_descriptions:");
                for access_description in value.accessdescs.iter()
                {
                    let access_method = hex::encode(
                        access_description.access_method.as_bytes(),
                    ); // Oid<'a>,
                    let access_location = general_name_to_string(
                        &access_description.access_location,
                    ); // GeneralName<'a>,
                    println!("\t\taccess_method: {access_method}");
                    println!("\t\taccess_location: {access_location}");
                }

                // SubjectInfoAccess
            },
            ParsedExtension::NSCertType(value) =>
            {
                println!("ns_cert_type:");
                let ssl_client = value.ssl_client(); // bool
                let ssl_server = value.ssl_server(); // bool
                let smime = value.smime(); // bool
                let object_signing = value.object_signing(); // bool
                let ssl_ca = value.ssl_ca(); // bool
                let smime_ca = value.smime_ca(); // bool
                let object_signing_ca = value.object_signing_ca(); // bool

                println!("\tssl_client: {}", ssl_client); // bool
                println!("\tssl_server: {}", ssl_server); // bool
                println!("\tsmime: {}", smime); // bool
                println!("\tobject_signing: {}", object_signing); // bool
                println!("\tssl_ca: {}", ssl_ca); // bool
                println!("\tsmime_ca: {}", smime_ca); // bool
                println!("\tobject_signing_ca: {}", object_signing_ca); // bool

                // NSCertType
            },
            ParsedExtension::NsCertComment(value) =>
            {
                println!("ns_cert_comment: {value}");
                // NsCertComment &str
            },
            ParsedExtension::IssuingDistributionPoint(value) =>
            {
                let distribution_point = value.distribution_point.clone(); // Option<DistributionPointName<'a>>,
                let only_contains_user_certs =
                    value.only_contains_user_certs.clone(); // bool,
                let only_contains_ca_certs =
                    value.only_contains_ca_certs.clone(); // bool,
                let only_some_reasons = value.only_some_reasons.clone(); // Option<ReasonFlags>,
                let indirect_crl = value.indirect_crl.clone(); // bool,
                let only_contains_attribute_certs =
                    value.only_contains_attribute_certs.clone(); // bool,
                println!("issuing_distribution_point:");
                if let Some(distribution_point) = distribution_point.clone()
                {
                    println!(
                        "\tdistribution_point: {}",
                        distribution_point_name_to_strings(distribution_point)
                            .join(", ")
                    );
                }
                println!(
                    "\tonly_contains_user_certs: {}",
                    only_contains_user_certs
                );
                println!(
                    "\tonly_contains_ca_certs: {}",
                    only_contains_ca_certs
                );
                if let Some(only_some_reasons) = only_some_reasons
                {
                    println!("\tonly_some_reasons: {}", only_some_reasons);
                }
                println!("\tindirect_crl: {}", indirect_crl);
                println!(
                    "\tonly_contains_attribute_certs: {}",
                    only_contains_attribute_certs
                );

                // IssuingDistributionPoint
            },
            ParsedExtension::CRLNumber(value) =>
            {
                println!("crl_number: {value}");
                // CRLNumber
            },
            ParsedExtension::ReasonCode(value) =>
            {
                println!("reason_code: {}", value.0);
                // ReasonCode
            },
            ParsedExtension::InvalidityDate(value) =>
            {
                println!("invalidity_date: {}", value.to_datetime());
                // InvalidityDate
            },
            ParsedExtension::SCT(value) =>
            {
                println!("signed_certificate_timestamps:");

                // SignedCertificateTimestamp
                for timestamp in value
                {
                    let mut mapping = Mapping::new();
                    mapping.insert(
                        Value::String(
                            "signed_certificate_timestamp".to_string(),
                        ),
                        Value::Mapping(signed_certificate_timestamp_to_map(
                            timestamp,
                        )),
                    );

                    println!("{}", serde_yaml::to_string(&mapping).unwrap());
                }
                // SCT
            },
            ParsedExtension::UnsupportedExtension { oid } =>
            {
                println!(
                    "unsupported_extension: {}",
                    hex::encode(oid.as_bytes())
                );
                // asn1_rs::Oid
            },
            ParsedExtension::ParseError { error } =>
            {
                println!("parse_error: {error:#?}")
                // der_parser::error::BerError
            },
            ParsedExtension::Unparsed =>
            {
                println!("extension: unparsed");
            },
        }
    }
    println!("public_key_bytes: {public_key_bytes}");
    println!("\n\x1b[1;38;2;240;79;120m{cert:#?}\x1b[0m");

    Ok(())
}

pub fn display_der_file(path: &Path) -> Result<()>
{
    let der_bytes = path.read_bytes()?;
    let certificate = CertificateDer::from(der_bytes);
    let raw_der_slice = certificate.as_ref();
    let (_, x509) = X509Certificate::from_der(raw_der_slice)?;

    display_x509_certificate(&x509);

    Ok(())
}
pub fn display_x509_certificate(x509: &X509Certificate) -> Result<()>
{
    println!("subject: {}", x509.subject());
    println!("issuer: {}", x509.issuer());
    println!("is ca: {}", x509.is_ca());
    println!("version: {}", x509.version());
    let pk = x509.public_key().parsed()?;
    println!(
        "public_key: {}",
        match pk
        {
            PublicKey::RSA(data) =>
            {
                format!("RSA {} bits", data.key_size().to_string())
            },
            PublicKey::EC(data) =>
            {
                format!("Elliptic Curve {} bits", data.key_size().to_string())

                // data: ECPoint<'a>
            },
            PublicKey::DSA(data) =>
            {
                format!("DSA {}", hex::encode(data))
                // data: &'a [u8]
            },
            PublicKey::GostR3410(data) =>
            {
                format!("GostR3410 {}", hex::encode(data))

                // data: &'a [u8]
            },
            PublicKey::GostR3410_2012(data) =>
            {
                format!("GostR3410_2012 {}", hex::encode(data))
                // data: &'a [u8]
            },
            PublicKey::Unknown(data) =>
            {
                format!("Unknown {}", hex::encode(data))
                // data: &'a [u8]
            },
        }
    );
    let validity = x509.validity();
    let not_after = validity.not_after.to_datetime();
    let not_after_datetime =
        DateTime::from_timestamp_secs(not_after.unix_timestamp()).unwrap();
    let not_after_delta = not_after_datetime - Utc::now();
    if validity.is_valid()
    {
        if let Some(duration) = validity.time_to_expiration()
        {
            println!(
                "valid, expires in: {duration_days} days and {duration_hours} \
                 hours",
                duration_days = duration.whole_days(),
                duration_hours =
                    (duration.whole_hours() - (duration.whole_days() * 24)),
            );
        }
    }
    else
    {
        println!(
            "invalid, expired {delta_days} days ago ({not_after_datetime})",
            delta_days = not_after_delta.num_days() * -1
        );
        // println!("    date: {not_after_datetime}",);
    }

    println!("");
    Ok(())
}
pub fn display_pem_file(path: &Path) -> Result<()>
{
    let pem_bytes = path.read_bytes()?;
    let pem_string = String::from_utf8(pem_bytes.clone()).unwrap();
    let mut data = Cursor::new(pem_string);

    let item = read_one(&mut data)?.unwrap();

    match item
    {
        Item::X509Certificate(raw_der_slice) =>
        {
            let (_, x509) = X509Certificate::from_der(&raw_der_slice)?;
            display_x509_certificate(&x509);
        },
        Item::Crl(crl) => println!("certificate revocation list: {:?}", crl),
        Item::Csr(csr) => println!("certificate signing request: {:?}", csr),
        Item::Pkcs1Key(key) => println!("rsa pkcs1 key {:?}", key),
        Item::Pkcs8Key(key) => println!("pkcs8 key {:?}", key),
        Item::Sec1Key(key) => println!("sec1 ec key {:?}", key),
        _ => println!("unhandled item"),
    }
    Ok(())
}

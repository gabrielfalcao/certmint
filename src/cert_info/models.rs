use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CertificateInformation {
    pub public_key: String,
    pub is_ca: bool,
    pub issuer: CertificateIssuerInformation,
    pub extensions: Vec<CertificateExtensionInformation>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CertificateIssuerInformation {
    pub issuer_common_names: Vec<String>,
    pub issuer_countries: Vec<String>,
    pub issuer_emails: Vec<String>,
    pub issuer_state_or_provinces: Vec<String>,
    pub issuer_localities: Vec<String>,
    pub issuer_organizations: Vec<String>,
    pub issuer_organizational_units: Vec<String>,
    pub issuer_rdns: Vec<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CertificateExtensionInformation {
    // https://docs.rs/x509-parser/latest/x509_parser/extensions/enum.ParsedExtension.html
    authority_key_identifier: Vec<String>,
    subject_key_identifier: Vec<String>,
    key_usage: Vec<String>,
    certificate_policies: Vec<String>,
    policy_mappings: Vec<String>,
    subject_alternative_name: Vec<String>,
    issuer_alternative_name: Vec<String>,
    basic_constraints: Vec<String>,
    name_constraints: Vec<String>,
    policy_constraints: Vec<String>,
    extended_key_usage: Vec<String>,
    crl_distribution_points: Vec<String>,
    inhibit_any_policy: Vec<String>,
    authority_info_access: Vec<String>,
    subject_info_access: Vec<String>,
    ns_cert_type: Vec<String>,
    ns_cert_comment: Vec<String>,
    issuing_distribution_point: Vec<String>,
    crl_number: Vec<String>,
    reason_code: Vec<String>,
    invalidity_date: Vec<String>,
}

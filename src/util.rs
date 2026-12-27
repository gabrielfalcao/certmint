use rcgen::{DnType, DnValue};
use time::OffsetDateTime;

pub fn parse_hexadecimal_string_into_bytes(
    bytes: &str,
) -> std::result::Result<Vec<u8>, String>
{
    Ok(hex::decode(bytes).map_err(|error| format!("invalid hexadecimal"))?)
}
pub fn parse_offset_datetime_rfc3339(
    rfc3339: &str,
) -> std::result::Result<OffsetDateTime, String>
{
    Ok(OffsetDateTime::parse(
        rfc3339,
        &time::format_description::well_known::Rfc3339,
    )
    .map_err(|error| {
        format!(
            "failed to parse RFC3339 format from string '{rfc3339}': {error}"
        )
    })?)
}
pub fn dn_type_to_string(dn_type: &DnType) -> String
{
    match dn_type
    {
        DnType::CountryName => "CountryName".to_string(),
        DnType::LocalityName => "LocalityName".to_string(),
        DnType::StateOrProvinceName => "StateOrProvinceName".to_string(),
        DnType::OrganizationName => "OrganizationName".to_string(),
        DnType::OrganizationalUnitName => "OrganizationalUnitName".to_string(),
        DnType::CommonName => "CommonName".to_string(),
        DnType::CustomDnType(_) => "CustomDnType".to_string(),
        _ => todo!(),
    }
}

pub fn dn_value_to_string(dn_value: &DnValue) -> String
{
    match dn_value
    {
        DnValue::Utf8String(data) => data.to_string(),
        DnValue::Ia5String(data) => data.as_str().to_string(),
        DnValue::PrintableString(data) => data.as_str().to_string(),
        DnValue::TeletexString(data) => data.as_str().to_string(),
        DnValue::BmpString(data) => hex::encode(data.as_bytes()),
        DnValue::UniversalString(data) => hex::encode(data.as_bytes()),
        _ => todo!(),
    }
}
pub fn days_to_seconds(days: u64) -> u64
{
    days * 60 * 60 * 24
}

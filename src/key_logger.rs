use base64::prelude::{Engine as _, BASE64_STANDARD};
use iocore::Path;
use rustls::KeyLog;
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry
{
    label: String,
    client_random: String, // base64
    secret: String,        // base64
}
impl Entry
{
    pub fn from_log(label: &str, client_random: &[u8], secret: &[u8]) -> Entry
    {
        let label = label.to_string();
        let client_random = BASE64_STANDARD.encode(client_random).to_string();
        let secret = BASE64_STANDARD.encode(secret).to_string();
        Entry {
            label,
            client_random,
            secret,
        }
    }

    pub fn to_json(&self) -> Result<String>
    {
        let mut result = serde_json::to_string(self)?;
        result.push_str("\n");
        Ok(result)
    }

    pub fn to_json_bytes(&self) -> Result<Vec<u8>>
    {
        let mut result = self.to_json()?.as_bytes().to_vec();
        Ok(result)
    }
}

#[derive(Clone, Debug)]
pub struct JsonKeyLogger
{
    filename: Path,
}
impl JsonKeyLogger
{
    pub fn new<T: Into<Path>>(path: T) -> JsonKeyLogger
    {
        let filename = Into::<Path>::into(path);
        JsonKeyLogger { filename }
    }
}
impl KeyLog for JsonKeyLogger
{
    fn log(&self, label: &str, client_random: &[u8], secret: &[u8])
    {
        let mut entries = if self.filename.exists()
        {
            self.filename.read_bytes().unwrap()
        }
        else
        {
            Vec::<u8>::new()
        };

        let entry = Entry::from_log(label, client_random, secret);
        entries.extend(entry.to_json_bytes().unwrap());
        self.filename.write(&entries).unwrap();
    }
}

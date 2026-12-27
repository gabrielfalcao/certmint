use std::io::{stdout, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

// use zerocopy::IntoBytes;
use clap::Parser;

use reqwest::blocking::ClientBuilder;
use crate::dispatch::ParserDispatcher;
use crate::{Error, JsonKeyLogger, Result};
#[derive(Parser, Debug, Clone)]
pub struct FetchOptCli
{
    #[arg()]
    server_name: String,
}
impl FetchOptCli {}
impl ParserDispatcher<Error> for FetchOptCli
{
    fn dispatch(&self) -> Result<()>
    {
        let server_name = self.server_name.to_string();
        let http = ClientBuilder::new()
            .use_rustls_tls()
            .build()?;
        let response = http
            .get(format!("https://{server_name}",))
            .send()?;

        println!("TLS certificates from {server_name}:");
        // Access the extensions from the response to get TLS properties
        if let Some(extensions) = response
            .extensions()
            .get::<reqwest::tls::TlsInfo>()
        {
            match extensions.peer_certificate()
            {
                Some(bytes) =>
                {
                    let pem_cert = pem::encode(&pem::Pem::new(
                        "CERTIFICATE".to_string(),
                        bytes.to_vec(),
                    ));
                    println!("Certificate:\n{}", pem_cert);
                },
                None =>
                {
                    println!("no certificates found")
                },
            }
        }
        else
        {
            println!("no TLS info found in response");
        }

        Ok(())
    }
}

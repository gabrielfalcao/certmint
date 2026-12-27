use std::net::{SocketAddr, SocketAddrV4};
use std::path::PathBuf;

use axum::handler::HandlerWithoutStateExt;
use axum::http::uri::Authority;
use axum::http::{StatusCode, Uri};
use axum::response::Redirect;
use axum::routing::get;
use axum::{BoxError, Router};
use axum_server::tls_rustls::RustlsConfig;
use clap::Parser;
use hyper::Method;
use iocore::Path;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::{Ports, Result, ServerOpt};

pub async fn main(cli: ServerOpt) -> Result<()>
{
    let app = Router::new()
        .route("/config/{ns}/{key}", get(config_key_handler))
        .route("/", get(index_handler));

    axum_server::bind_rustls(cli.addr(), cli.get_rustls_config().await?)
        .serve(app.into_make_service())
        .await?;
    Ok(())
}

#[allow(dead_code)]
pub async fn config_key_handler() -> &'static str
{
    "Hello, World!"
}
#[allow(dead_code)]
pub async fn index_handler(method: Method, uri: Uri, body: String) -> String
{
    format!("hello world => {method} => {uri} => {body}")
}

#[allow(dead_code)]
pub async fn redirect_http_to_https(ports: Ports)
{
    fn make_https(
        uri: Uri,
        https_port: u16,
    ) -> std::result::Result<Uri, BoxError>
    {
        let mut parts = uri.into_parts();

        parts.scheme = Some(axum::http::uri::Scheme::HTTPS);
        parts.authority = Some(format!("localhost:{https_port}").parse()?);

        if parts.path_and_query.is_none()
        {
            parts.path_and_query = Some("/".parse().unwrap());
        }

        Ok(Uri::from_parts(parts)?)
    }

    let redirect = move |uri: Uri| async move {
        match make_https(uri, ports.https)
        {
            Ok(uri) => Ok(Redirect::permanent(&uri.to_string())),
            Err(error) =>
            {
                tracing::warn!(%error, "failed to convert URI to HTTPS");
                Err(StatusCode::BAD_REQUEST)
            },
        }
    };

    let addr = SocketAddr::from(([127, 0, 0, 1], ports.http));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, redirect.into_make_service()).await;
}

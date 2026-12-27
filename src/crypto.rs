// https://docs.rs/rustls/latest/rustls/crypto/struct.CryptoProvider.html#which-elements-are-required
use rustls::crypto::ring;

pub fn provider() -> rustls::crypto::CryptoProvider
{
    rustls::crypto::CryptoProvider {
        key_provider: &HsmKeyLoader,
        ..ring::default_provider()
    }
}

#[derive(Debug)]
struct HsmKeyLoader;

impl rustls::crypto::KeyProvider for HsmKeyLoader
{
    fn load_private_key(
        &self,
        key_der: pki_types::PrivateKeyDer<'static>,
    ) -> Result<Arc<dyn rustls::sign::SigningKey>, rustls::Error>
    {
        fictious_hsm_api::load_private_key(key_der)
    }
}

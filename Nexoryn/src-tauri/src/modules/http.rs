use serde_json::Value;

pub fn fetch(endpoint: &str, params: &[(&str, &str)]) -> Result<Value, String> {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let mut url = url::Url::parse(endpoint).unwrap();
    url.query_pairs_mut().extend_pairs(params.iter().copied());
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(9)))
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into();
    agent
        .get(url.as_str())
        .header("User-Agent", "Nexoryn/0.1 Windows Desktop")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(404) => "not-found".to_owned(),
            _ => e.to_string(),
        })?
        .body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_json()
        .map_err(|e| e.to_string())
}

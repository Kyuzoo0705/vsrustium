//! request.rs `send` through ureq: Android has no `curl`, so the request goes out from Rust with rustls and the
//! bundled Mozilla roots.

use std::sync::Once;

use ureq::Agent;
use ureq::http::Request as HttpRequest;

use super::{Request, Response, SessionProxy};

pub(super) fn resolve_proxy_with(_url: &str, _proxy: Option<&SessionProxy>) -> Option<String> {
    Some("DIRECT".to_owned())
}

// shortcut: no GSS-API binding on Android, so proxies that need Kerberos fail; add one with the Termux relay.
pub(super) fn lookup_kerberos_authorization(_spn: &str) -> anyhow::Result<String> {
    anyhow::bail!("Kerberos is not available on Android")
}

pub(super) fn send(options: &Request, _proxy: Option<&SessionProxy>, _authorization: Option<&str>) -> anyhow::Result<Response> {
    // ureq's rustls client takes the process-wide provider; ring builds for Android without CMake like aws-lc-rs.
    static PROVIDER: Once = Once::new();
    PROVIDER.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
    // shortcut: `http.proxy` and the proxy variables are not read on Android; requests go direct.
    let agent: Agent = Agent::config_builder().http_status_as_error(false).timeout_global(Some(options.timeout)).build().into();
    let mut request = HttpRequest::builder().method(options.method).uri(options.url);
    for (name, value) in options.headers {
        request = request.header(*name, *value);
    }
    let request = match options.body {
        Some(body) => request.body(body),
        None => request.body(&[][..]),
    }
    .map_err(|error| anyhow::anyhow!("{error}"))?;
    let response = agent.run(request).map_err(|error| anyhow::anyhow!("{error}"))?;
    let status = response.status().as_u16();
    // A VSIX may be hundreds of MB; ureq's convenience reads cap at 10 MB.
    let body = response.into_body().into_with_config().limit(512 * 1024 * 1024).read_to_vec().map_err(|error| anyhow::anyhow!("{error}"))?;
    Ok(Response { status, body })
}

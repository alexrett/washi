//! The HTTP client GPUI loads web images with (`![](https://…)`): plain
//! GETs on `ureq`, each on a thread of its own. Without one, GPUI refuses
//! every web URL.

use std::sync::Arc;
use std::time::Duration;

use futures::future::BoxFuture;
use gpui_kit::http_client::{AsyncBody, HttpClient, Method, Request, Response, Url, http::HeaderValue};

/// Largest image worth downloading.
const LIMIT: u64 = 30 * 1024 * 1024;

pub struct Client {
    agent: ureq::Agent,
    user_agent: HeaderValue,
}

impl Client {
    pub fn new() -> Arc<Self> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .timeout_connect(Some(Duration::from_secs(10)))
            .user_agent(concat!("Washi/", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        Arc::new(Self {
            agent,
            user_agent: HeaderValue::from_static(concat!("Washi/", env!("CARGO_PKG_VERSION"))),
        })
    }
}

impl HttpClient for Client {
    fn user_agent(&self) -> Option<&HeaderValue> {
        Some(&self.user_agent)
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(&self, request: Request<AsyncBody>) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let agent = self.agent.clone();
        let url = request.uri().to_string();
        let method = request.method().clone();
        Box::pin(async move {
            anyhow::ensure!(method == Method::GET, "only GET requests: {method} {url}");
            let (tx, rx) = futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let result = agent.get(&url).call().map_err(anyhow::Error::from).and_then(|mut response| {
                    let status = response.status().as_u16();
                    let bytes = response.body_mut().with_config().limit(LIMIT).read_to_vec()?;
                    Ok((status, bytes))
                });
                let _ = tx.send(result);
            });
            let (status, bytes) = rx.await??;
            Ok(Response::builder().status(status).body(AsyncBody::from(bytes))?)
        })
    }
}

//! A process that installed a rustls provider gets that provider in wtransport's own TLS configs,
//! whatever provider features are compiled in. With `--all-features` both ring and aws-lc-rs are
//! compiled, and the configs used to take ring regardless of what the process had chosen.
//!
//! The installed provider here offers one key-exchange group, ML-KEM-768, counted each time it
//! is used. A server and a client built with the plain builders must agree on it: had either
//! taken a compiled-in default instead, the handshake would agree a classical group (or none) and
//! the count would stay at zero.
//!
//! Control: make `default_crypto_provider` return `compiled_crypto_provider()` alone and this
//! test fails.

#![cfg(all(
    feature = "self-signed",
    any(feature = "aws-lc-rs", feature = "aws-lc-rs-fips")
))]

use std::sync::atomic::{AtomicUsize, Ordering};

use rustls::crypto::{
    aws_lc_rs, ActiveKeyExchange, CompletedKeyExchange, CryptoProvider, SupportedKxGroup,
};
use rustls::{NamedGroup, ProtocolVersion};
use wtransport::{ClientConfig, Endpoint, Identity, ServerConfig};

static USES: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug)]
struct Counted(&'static dyn SupportedKxGroup);

impl SupportedKxGroup for Counted {
    fn start(&self) -> Result<Box<dyn ActiveKeyExchange>, rustls::Error> {
        USES.fetch_add(1, Ordering::SeqCst);
        self.0.start()
    }

    fn start_and_complete(&self, peer: &[u8]) -> Result<CompletedKeyExchange, rustls::Error> {
        USES.fetch_add(1, Ordering::SeqCst);
        self.0.start_and_complete(peer)
    }

    fn name(&self) -> NamedGroup {
        self.0.name()
    }

    fn usable_for_version(&self, version: ProtocolVersion) -> bool {
        self.0.usable_for_version(version)
    }
}

static ML_KEM_768: Counted = Counted(aws_lc_rs::kx_group::MLKEM768);

#[test]
fn the_installed_provider_is_the_one_both_ends_use() {
    CryptoProvider {
        kx_groups: vec![&ML_KEM_768],
        ..aws_lc_rs::default_provider()
    }
    .install_default()
    .expect("nothing installed a provider before this test");

    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let identity = Identity::self_signed(["localhost"]).unwrap();
        let hash = identity.certificate_chain().as_slice()[0].hash();
        let server = Endpoint::server(
            ServerConfig::builder()
                .with_bind_default(0)
                .with_identity(identity)
                .build(),
        )
        .unwrap();
        let port = server.local_addr().unwrap().port();
        let accepted = tokio::spawn(async move {
            let request = server.accept().await.await.unwrap();
            request.accept().await.unwrap()
        });

        let client = Endpoint::client(
            ClientConfig::builder()
                .with_bind_default()
                .with_server_certificate_hashes([hash])
                .build(),
        )
        .unwrap();
        let connection = client
            .connect(format!("https://localhost:{port}/"))
            .await
            .expect("both ends agree the installed provider's ML-KEM-768");
        accepted.await.unwrap();
        drop(connection);
    });

    assert!(
        USES.load(Ordering::SeqCst) >= 2,
        "the installed provider's group was not used by both ends"
    );
}

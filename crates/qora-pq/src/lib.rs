//! Host-only integration with the exact SDK revision used by published Edgenet.
//! This module supplies no SBF syscall and does not change native signer semantics.
pub const SDK_REVISION: &str = "68650ae75301f169e060698457594c9339b1bb4f";
#[cfg(feature = "experimental-pq")]
mod conformance;
#[cfg(feature = "experimental-pq")]
mod native;

pub fn execute(request: serde_json::Value) -> Result<serde_json::Value, String> {
    #[cfg(feature = "experimental-pq")]
    {
        native::execute(request)
    }
    #[cfg(not(feature = "experimental-pq"))]
    {
        let _ = request;
        Err("UNSUPPORTED: native SDK integration is disabled; build qora-cli with --features experimental-pq. No Ed25519 fallback was attempted.".into())
    }
}

#[cfg(all(test, not(feature = "experimental-pq")))]
#[test]
fn disabled_native_integration_never_downgrades() {
    let error =
        execute(serde_json::json!({"op":"keygen","scheme":"ml-dsa-44","experimental":true}))
            .unwrap_err();
    assert!(error.starts_with("UNSUPPORTED:"));
    assert!(error.contains("No Ed25519 fallback"));
}

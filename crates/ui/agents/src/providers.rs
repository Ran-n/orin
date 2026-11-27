// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:58:27.525538
//+ Revised: 	2026/11/18 12:59:02.620332
// -----------------------------------------------------------------------------

//! Provider discovery: each provider is probed on its own thread, all at once.

use orin_agents::{Provider, ProviderStatus};

pub fn probe_all_in(path: Option<&std::ffi::OsStr>) -> Vec<(Provider, ProviderStatus)> {
    std::thread::scope(|scope| {
        let probes =
            Provider::ALL.map(|provider| (provider, scope.spawn(move || provider.probe_in(path))));
        probes
            .into_iter()
            .map(|(provider, probe)| {
                (
                    provider,
                    probe.join().unwrap_or_else(|_| failed_probe(provider)),
                )
            })
            .collect()
    })
}

/// A probe whose thread panicked: the provider shows as unavailable, with a hint to retry.
fn failed_probe(provider: Provider) -> ProviderStatus {
    tracing::error!(provider = provider.label(), "Agent discovery failed");
    ProviderStatus {
        available: false,
        executable: None,
        error: Some("Agent discovery failed. Refresh to try again.".into()),
        package: None,
    }
}

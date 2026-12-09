// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.571090
//+ Revised: 	2026/11/30 01:00:26.171260
// -----------------------------------------------------------------------------

//! Where the account service answers. Release builds always ask the production service over
//! HTTPS; debug builds ask the local development server, or `ORIN_ACCOUNT_SERVICE`, over plain
//! HTTP too, as `ORIN_UPDATE_SOURCES` does for the updater. The UI test driver (`--test-driver`)
//! honours the variable in either build, so the release build the resource budgets measure can be
//! signed in to a local stand-in.

use orin_http::Https;

/// The service every release build uses.
pub const PRODUCTION: &str = "https://api.orin.breren.com";
/// The development server a debug build asks by default (`cargo run --bin orin-backend`).
pub const DEVELOPMENT: &str = "http://127.0.0.1:8090";

/// Which kind of build is asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Release,
    Debug,
}

impl Build {
    pub fn current() -> Self {
        if cfg!(debug_assertions) {
            Self::Debug
        } else {
            Self::Release
        }
    }
}

/// The service's address, without a trailing slash, and whether plain HTTP is allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub url: String,
    pub https: Https,
}

impl Endpoint {
    /// The service this build asks.
    pub fn current() -> Self {
        Self::for_build(Build::current(), named().as_deref())
    }

    /// The service the UI test driver asks: the variable's in either build, else this build's.
    pub fn for_test_driver() -> Self {
        Self::for_driver(Build::current(), named().as_deref())
    }

    /// The service the test driver of a `build` asks when the variable holds `named`.
    pub fn for_driver(build: Build, named: Option<&str>) -> Self {
        let named = named.map(str::trim).filter(|url| !url.is_empty());
        named.map_or_else(
            || Self::for_build(build, None),
            |url| Self::at(url, Https::Optional),
        )
    }

    /// The service `build` asks when the override variable holds `named`: a release build ignores
    /// it, and an empty one names nothing.
    pub fn for_build(build: Build, named: Option<&str>) -> Self {
        match (build, named.map(str::trim).filter(|url| !url.is_empty())) {
            (Build::Release, _) => Self::at(PRODUCTION, Https::Required),
            (Build::Debug, Some(url)) => Self::at(url, Https::Optional),
            (Build::Debug, None) => Self::at(DEVELOPMENT, Https::Optional),
        }
    }

    /// The service at `url`, fetched under `https`.
    pub fn at(url: &str, https: Https) -> Self {
        Self {
            url: url.trim_end_matches('/').to_owned(),
            https,
        }
    }
}

/// The override variable's value. Spelled out, so `.env.example`'s test finds the variable read.
fn named() -> Option<String> {
    std::env::var("ORIN_ACCOUNT_SERVICE").ok()
}

#[cfg(test)]
mod tests {
    use super::{Build, DEVELOPMENT, Endpoint, PRODUCTION};
    use orin_http::Https;

    #[test]
    fn unit_a_release_build_always_asks_production_over_https() {
        let endpoint = Endpoint::for_build(Build::Release, Some("http://127.0.0.1:9"));
        assert_eq!(endpoint, Endpoint::at(PRODUCTION, Https::Required));
        assert_eq!(
            Endpoint::for_build(Build::Release, None).url,
            "https://api.orin.breren.com"
        );
    }

    #[test]
    fn unit_a_debug_build_asks_the_development_server_unless_told_otherwise() {
        let local = Endpoint::for_build(Build::Debug, None);
        assert_eq!(local, Endpoint::at(DEVELOPMENT, Https::Optional));
        assert_eq!(Endpoint::for_build(Build::Debug, Some("  ")), local);
        let named = Endpoint::for_build(Build::Debug, Some("http://127.0.0.1:5000/"));
        assert_eq!(named.url, "http://127.0.0.1:5000");
        assert_eq!(named.https, Https::Optional);
    }

    #[test]
    fn unit_the_test_driver_honours_the_variable_in_either_build() {
        for build in [Build::Release, Build::Debug] {
            let named = Endpoint::for_driver(build, Some("http://127.0.0.1:5000"));
            assert_eq!(
                named,
                Endpoint::at("http://127.0.0.1:5000", Https::Optional)
            );
            assert_eq!(
                Endpoint::for_driver(build, None),
                Endpoint::for_build(build, None)
            );
        }
    }
}

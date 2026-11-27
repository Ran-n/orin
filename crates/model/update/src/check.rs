// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:37.806031
//+ Revised: 	2026/11/24 07:48:15.124543
// -----------------------------------------------------------------------------

//! Deciding, from the sources' answers, whether this copy of Orin has an update.

use super::{
    release::{Asset, Release, UpdateError},
    source::ReleaseSource,
    target::{asset_name, checksum_name, signature_name},
};
use semver::Version;

/// The result of the last check, as the banner and Settings › Updates show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    /// Built from source: never checks, never installs.
    SourceBuild,
    UpToDate,
    /// A newer release with a build for this system, its checksum and its signature.
    Available {
        release: Release,
        asset: Asset,
        checksum: Asset,
        signature: Asset,
    },
    /// A newer release without a build (or its checksum or signature) for this system.
    NoBuild(Version),
    /// A newer release the user chose to skip; it stays quiet until a newer one appears.
    Skipped(Version),
    /// Every source failed, with each one's reason, in the order they were asked.
    Failed(Vec<(&'static str, String)>),
}

impl UpdateStatus {
    /// The Settings status line; `checked` is the local time of the check, like `14:02`.
    pub fn message(&self, checked: &str) -> String {
        match self {
            Self::SourceBuild => {
                "This copy was built from source. Update it with git pull and a new build.".into()
            }
            Self::UpToDate => format!("Orin is up to date (checked {checked})."),
            Self::Available { release, .. } => {
                format!("Orin {} is available (checked {checked}).", release.version)
            }
            Self::NoBuild(version) => {
                format!("Orin {version} is out, but has no build for this system yet.")
            }
            Self::Skipped(version) => {
                format!("Orin {version} is available; you chose to skip it (checked {checked}).")
            }
            Self::Failed(reasons) => failure_message(reasons),
        }
    }

    /// This result, for someone who chose to skip `skipped` while the check ran: an offer of that
    /// version or an older one is a skipped one.
    pub fn respecting(self, skipped: Option<&Version>) -> Self {
        match self {
            Self::Available { release, .. } if is_skipped(&release.version, skipped) => {
                Self::Skipped(release.version)
            }
            other => other,
        }
    }

    /// The version the banner offers, if any.
    pub fn offered(&self) -> Option<&Version> {
        match self {
            Self::Available { release, .. } => Some(&release.version),
            _ => None,
        }
    }
}

/// Whether `candidate` should be offered to someone running `current`: it must be newer, and a
/// pre-release is only offered to someone already on a pre-release.
pub fn is_offered(current: &Version, candidate: &Version) -> bool {
    candidate > current && is_considered(current, candidate)
}

/// Whether someone running `current` is ever offered releases like `candidate`.
fn is_considered(current: &Version, candidate: &Version) -> bool {
    candidate.pre.is_empty() || !current.pre.is_empty()
}

/// Ask every source at once and decide on the newest release any of them reports, so one forge
/// that hides a release (or can't answer) doesn't hide it from Orin. When two report the same
/// version the earlier source's is used. A source build asks nobody.
pub fn check(
    sources: &[Box<dyn ReleaseSource + Send + Sync>],
    current: &Version,
    target: Option<&str>,
    skipped: Option<&Version>,
) -> UpdateStatus {
    let Some(target) = target else {
        return UpdateStatus::SourceBuild;
    };
    match newest_release(sources, current) {
        Ok(Some(release)) => decide(release, current, target, skipped),
        Ok(None) => UpdateStatus::UpToDate,
        Err(failures) => {
            tracing::warn!(target: "orin::update", ?failures, "Update check failed at every source");
            UpdateStatus::Failed(failures)
        }
    }
}

/// The newest release any source reports to someone running `current`, `None` when each of them
/// reports only a pre-release they aren't offered, or every source's reason when none answers.
/// GitLab's newest may be a pre-release, which must not hide a stable one GitHub reports.
fn newest_release(
    sources: &[Box<dyn ReleaseSource + Send + Sync>],
    current: &Version,
) -> Result<Option<Release>, Vec<(&'static str, String)>> {
    let mut failures = Vec::new();
    let mut newest: Option<Release> = None;
    let mut answered = false;
    for (source, answer) in sources.iter().zip(ask_all(sources)) {
        match answer {
            Ok(release) => {
                tracing::debug!(target: "orin::update", source = source.name(), version = %release.version, "latest release read");
                answered = true;
                if is_considered(current, &release.version) {
                    newest = newer_of(newest, release);
                }
            }
            Err(error) => {
                tracing::debug!(target: "orin::update", source = source.name(), %error, "release source failed");
                failures.push((source.name(), error.to_string()));
            }
        }
    }
    if answered { Ok(newest) } else { Err(failures) }
}

/// The later of the two releases; on a tie the one already held (from the earlier source) stays.
fn newer_of(held: Option<Release>, candidate: Release) -> Option<Release> {
    match held {
        Some(held) if held.version >= candidate.version => Some(held),
        _ => Some(candidate),
    }
}

/// The Settings text for every source's reason the check failed.
fn failure_message(reasons: &[(&'static str, String)]) -> String {
    let joined = reasons
        .iter()
        .map(|(source, reason)| format!("{source}: {reason}"))
        .collect::<Vec<_>>()
        .join("; ");
    format!("Couldn't check for updates: {joined}.")
}

/// Every source's answer, in the order of `sources`, asked at the same time so a slow or
/// hanging source costs no more than its own timeout.
fn ask_all(sources: &[Box<dyn ReleaseSource + Send + Sync>]) -> Vec<Result<Release, UpdateError>> {
    std::thread::scope(|scope| {
        let asked: Vec<_> = sources
            .iter()
            .map(|source| scope.spawn(move || source.latest()))
            .collect();
        asked
            .into_iter()
            .map(|answer| {
                answer.join().unwrap_or_else(|_| {
                    tracing::error!(target: "orin::update", "A release source panicked");
                    Err(UpdateError::Network(
                        "the check stopped unexpectedly".into(),
                    ))
                })
            })
            .collect()
    })
}

fn decide(
    release: Release,
    current: &Version,
    target: &str,
    skipped: Option<&Version>,
) -> UpdateStatus {
    if !is_offered(current, &release.version) {
        return UpdateStatus::UpToDate;
    }
    offer(release, target, skipped)
}

/// The offer for a newer release: available with its build, or no build, or skipped by the user.
fn offer(release: Release, target: &str, skipped: Option<&Version>) -> UpdateStatus {
    let Some((asset, checksum, signature)) = build_assets(&release, target) else {
        return UpdateStatus::NoBuild(release.version);
    };
    if is_skipped(&release.version, skipped) {
        return UpdateStatus::Skipped(release.version);
    }
    UpdateStatus::Available {
        release,
        asset,
        checksum,
        signature,
    }
}

/// Whether the user skipped `version`, or a newer one.
fn is_skipped(version: &Version, skipped: Option<&Version>) -> bool {
    skipped.is_some_and(|skipped| skipped >= version)
}

/// The build for `target` with its checksum and signature; `None` when any of the three is missing.
fn build_assets(release: &Release, target: &str) -> Option<(Asset, Asset, Asset)> {
    let name = asset_name(&release.version, target);
    Some((
        release.asset(&name).cloned()?,
        release.asset(&checksum_name(&name)).cloned()?,
        release.asset(&signature_name(&name)).cloned()?,
    ))
}

#[cfg(test)]
mod tests;

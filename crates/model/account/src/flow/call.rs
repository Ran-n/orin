// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.944646
//+ Revised: 	2026/11/29 23:27:57.944646
// -----------------------------------------------------------------------------

//! The requests the card makes, and the states that offer each one.

use super::Phase;

/// The requests the card makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Register,
    SignIn,
    Recover,
    SignOut,
    SignOutOthers,
    Sessions,
    ChangePassword,
    DeleteAccount,
    Check,
}

impl Call {
    /// Its name in the log and the test driver.
    pub fn key(self) -> &'static str {
        match self {
            Self::Register => "register",
            Self::SignIn => "sign_in",
            Self::Recover => "recover",
            Self::SignOut => "sign_out",
            Self::SignOutOthers => "sign_out_others",
            Self::Sessions => "sessions",
            Self::ChangePassword => "change_password",
            Self::DeleteAccount => "delete_account",
            Self::Check => "check",
        }
    }

    /// The states that offer this request.
    pub(super) fn offered_in(self, phase: Phase) -> bool {
        match phase {
            Phase::SignedOut => matches!(self, Self::Register | Self::SignIn | Self::Recover),
            Phase::SignedIn => !matches!(self, Self::Register | Self::SignIn | Self::Recover),
            Phase::Unreachable => matches!(self, Self::Check | Self::SignOut),
            Phase::Working(_) | Phase::RecoveryCode => false,
        }
    }
}

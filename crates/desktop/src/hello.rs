//! Windows Hello gates the UI. Windows protects the optional key copy for
//! LOCAL=user, not against other programs running under the same account.
use crypto::{Error, Result, SharedSecret};
use std::path::{Path, PathBuf};
use windows::{
    Security::{
        Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier},
        Cryptography::{CryptographicBuffer, DataProtection::DataProtectionProvider},
    },
    Win32::{Foundation::HWND, System::WinRT::IUserConsentVerifierInterop},
    core::{Array, HSTRING, factory},
};
use windows_future::IAsyncOperation;
use zeroize::Zeroize;

pub fn file(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".safetie-hello");
    name.into()
}

#[allow(unsafe_code)]
fn prompt(
    hwnd: isize,
    enroll: bool,
) -> windows::core::Result<IAsyncOperation<UserConsentVerificationResult>> {
    let verifier: IUserConsentVerifierInterop = factory::<UserConsentVerifier, _>()?;
    let message = if enroll {
        "Включить вход в SafeTie через Windows Hello"
    } else {
        "Открыть профиль SafeTie"
    };
    // SAFETY: invoked synchronously on the UI thread with the live eframe
    // window handle. The COM interface returns the requested WinRT operation.
    unsafe {
        verifier.RequestVerificationForWindowAsync(HWND(hwnd as *mut _), &HSTRING::from(message))
    }
}
pub struct Challenge(Option<IAsyncOperation<UserConsentVerificationResult>>);
impl Challenge {
    pub fn start(hwnd: isize, enroll: bool) -> Self {
        Self(if hwnd == 0 {
            None
        } else {
            prompt(hwnd, enroll).ok()
        })
    }
    fn verify(self) -> bool {
        self.0.and_then(|op| op.join().ok()) == Some(UserConsentVerificationResult::Verified)
    }
}
fn protect(input: &[u8], encrypt: bool) -> windows::core::Result<Array<u8>> {
    let buffer = CryptographicBuffer::CreateFromByteArray(input)?;
    let result = if encrypt {
        DataProtectionProvider::CreateOverloadExplicit(&HSTRING::from("LOCAL=user"))?
            .ProtectAsync(&buffer)?
            .join()?
    } else {
        DataProtectionProvider::new()?
            .UnprotectAsync(&buffer)?
            .join()?
    };
    let mut bytes = Array::new();
    CryptographicBuffer::CopyToByteArray(&result, &mut bytes)?;
    Ok(bytes)
}
pub fn forget(path: &Path) -> Result<()> {
    match std::fs::remove_file(file(path)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}
pub fn enroll(path: &Path, challenge: Challenge, key: &[u8]) -> Result<()> {
    use std::io::Write;
    if !challenge.verify() {
        return Err(Error::Invalid);
    }
    let wrapped = protect(key, true).map_err(|_| Error::Invalid)?;
    let mut out = std::fs::File::create_new(file(path))?;
    out.write_all(&wrapped)?;
    out.sync_all()?;
    Ok(())
}
pub fn unlock(path: &Path, challenge: Challenge) -> Result<SharedSecret> {
    if !challenge.verify() {
        return Err(Error::Invalid);
    }
    let path = file(path);
    if std::fs::metadata(&path)?.len() > 65536 {
        return Err(Error::Invalid);
    }
    let mut bytes = protect(&std::fs::read(path)?, false).map_err(|_| Error::Invalid)?;
    let mut key = SharedSecret::default();
    let valid = bytes.len() == key.len();
    if valid {
        key.copy_from_slice(&bytes);
    }
    bytes[..].zeroize();
    if !valid {
        return Err(Error::Invalid);
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    #[test]
    fn local_protection_roundtrip() {
        let key = [42; 32];
        let protected = super::protect(&key, true).unwrap();
        assert_ne!(&protected[..], &key);
        assert_eq!(&super::protect(&protected, false).unwrap()[..], &key);
        assert!(!super::Challenge::start(0, false).verify());
    }
}

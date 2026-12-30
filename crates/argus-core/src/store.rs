//! The copy installed from Microsoft Store: whether this is it, and what its
//! container asks to be done another way.
//!
//! Windows gives a packaged app a private view of `HKEY_CURRENT_USER`: what it
//! writes there, no other program sees. The startup switches of other programs
//! belong in the real registry, so this copy has Windows's own `reg.exe`, which
//! runs outside the container, write them.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::LazyLock;

use windows::Win32::System::Threading::{CREATE_NO_WINDOW, GetCurrentProcess};

/// The package's name in Partner Center, as `packaging/msix/AppxManifest.xml`
/// has it.
pub const PACKAGE: &str = "Jamoliddin.Vazifagir";
/// The manifest's startup task.
pub const STARTUP_TASK: &str = "VazifagirStartup";

/// Whether this process runs from the Store package. A program another
/// packaged app started may carry that app's identity, so the name counts.
pub fn packaged() -> bool {
    static PACKAGED: LazyLock<bool> = LazyLock::new(|| {
        crate::package::identity(unsafe { GetCurrentProcess() })
            .is_some_and(|identity| is_ours(&identity.full_name))
    });
    *PACKAGED
}

fn is_ours(full_name: &str) -> bool {
    full_name
        .strip_prefix(PACKAGE)
        .is_some_and(|rest| rest.starts_with('_'))
}

pub(crate) enum Data<'a> {
    Binary(&'a [u8]),
    Dword(u32),
}

impl Data<'_> {
    fn arguments(&self) -> [String; 2] {
        match self {
            Self::Binary(bytes) => [
                "REG_BINARY".into(),
                bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
            ],
            Self::Dword(value) => ["REG_DWORD".into(), value.to_string()],
        }
    }
}

/// Writes a value under the real `HKEY_CURRENT_USER`; false when it was refused.
pub(crate) fn write_user_value(key: &str, name: &str, data: &Data) -> bool {
    let [kind, data] = data.arguments();
    reg(&[
        "add",
        &format!(r"HKCU\{key}"),
        "/v",
        name,
        "/t",
        &kind,
        "/d",
        &data,
        "/f",
    ])
}

/// Deletes a value under the real `HKEY_CURRENT_USER`; false when it is not
/// there or was refused.
pub(crate) fn delete_user_value(key: &str, name: &str) -> bool {
    reg(&["delete", &format!(r"HKCU\{key}"), "/v", name, "/f"])
}

fn reg(arguments: &[&str]) -> bool {
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let program = std::path::Path::new(&system).join(r"System32\reg.exe");
    match Command::new(program)
        .args(arguments)
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
    {
        Ok(output) => output.status.success(),
        Err(error) => {
            crate::diagnostics::warn("store reg.exe", format!("{:?}", error.kind()));
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_package_counts() {
        assert!(is_ours("Jamoliddin.Vazifagir_0.9.2.0_x64__abcdefghjkmnp"));
        assert!(!is_ours("Jamoliddin.VazifagirX_0.9.2.0_x64__abcdefghjkmnp"));
        assert!(!is_ours("Jamoliddin.Vebgir_0.3.2.0_x64__abcdefghjkmnp"));
        assert!(!packaged());
    }

    #[test]
    fn values_are_told_to_reg_in_its_own_form() {
        assert_eq!(
            Data::Binary(&[3, 0, 255]).arguments(),
            ["REG_BINARY", "0300ff"]
        );
        assert_eq!(Data::Dword(2).arguments(), ["REG_DWORD", "2"]);
    }
}

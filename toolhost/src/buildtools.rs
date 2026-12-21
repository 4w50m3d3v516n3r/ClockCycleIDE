//! Microsoft's C++ build tools, which Rust needs on Windows to link a program's build scripts. They aren't ours to
//! give away: winget installs Microsoft's own package, with only the two parts that Rust needs. Windows asks for
//! administrator rights, and Visual Studio's installer shows how far it is.

use crate::R;

#[cfg(any(windows, test))]
const PACKAGE: &str = "Microsoft.VisualStudio.2022.BuildTools";
/// The compiler and linker for x64, and the Windows SDK with its libraries (`kernel32.lib`).
#[cfg(any(windows, test))]
const PARTS: [&str; 2] = ["Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "Microsoft.VisualStudio.Component.Windows11SDK.26100"];

/// winget's arguments: Microsoft's package by its exact name, its licence accepted (Setup shows where it is), and for
/// Visual Studio's installer a window that shows its progress without asking anything.
#[cfg(any(windows, test))]
fn arguments() -> Vec<String> {
    let parts: String = PARTS.iter().map(|p| format!(" --add {p}")).collect();
    let installer = format!("--passive --wait --norestart{parts}");
    let fixed = ["install", "--id", PACKAGE, "--exact", "--source", "winget", "--accept-package-agreements", "--accept-source-agreements"];
    fixed.iter().map(|a| a.to_string()).chain(["--disable-interactivity".into(), "--override".into(), installer]).collect()
}

#[cfg(windows)]
pub fn install() -> R<()> {
    use crate::os::build_tools;
    if build_tools() {
        return Ok(());
    }
    eprintln!(
        "{}",
        cc_lang::t!(
            "Installing Microsoft's C++ build tools with winget. Windows asks for administrator rights, then Visual Studio's installer shows how far it is"
        )
    );
    // winget writes to standard output, which is for our messages: its words go to standard error, as ours do.
    let done = std::process::Command::new("winget").args(arguments()).stdout(std::io::stderr()).status();
    let code = match done {
        Err(e) => {
            return Err(cc_lang::t!(
                "cannot start winget ({e}). Install the build tools yourself: \"Build Tools for Visual Studio\" from visualstudio.microsoft.com, with \"Desktop development with C++\""
            ));
        }
        Ok(s) => s.code().unwrap_or(-1),
    };
    if build_tools() {
        Ok(())
    } else {
        Err(cc_lang::t!(
            "winget ended with {code:#x}, and the C++ build tools are still missing. If Visual Studio or its Build Tools are there already, add \"Desktop development with C++\" in the Visual Studio Installer"
        ))
    }
}

/// Linux has its packages: `build-essential` brings `cc`.
#[cfg(not(windows))]
pub fn install() -> R<()> {
    Err(cc_lang::t!("install a C compiler from your distribution's packages (build-essential), then check again"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn microsofts_package_with_two_parts() {
        let a = super::arguments();
        assert_eq!(a[..3], ["install", "--id", "Microsoft.VisualStudio.2022.BuildTools"]);
        let installer = a.last().unwrap();
        assert!(installer.starts_with("--passive --wait --norestart --add "), "{installer}");
        assert_eq!(installer.matches("--add").count(), 2);
    }

    /// The PC that runs the tests builds programs: it has them.
    #[test]
    fn this_pc_has_them() {
        assert!(crate::os::build_tools());
    }
}

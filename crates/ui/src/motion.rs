/// Read the desktop's animation preference before GPUI creates the first window.
pub(crate) fn reduce_motion() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::c_void;

        #[link(name = "user32")]
        unsafe extern "system" {
            fn SystemParametersInfoW(
                action: u32,
                param: u32,
                value: *mut c_void,
                flags: u32,
            ) -> i32;
        }

        const GET_CLIENT_AREA_ANIMATION: u32 = 0x1042;
        let mut enabled: i32 = 0;
        // The API writes a Win32 BOOL into the supplied pointer.
        let succeeded = unsafe {
            SystemParametersInfoW(
                GET_CLIENT_AREA_ANIMATION,
                0,
                (&mut enabled as *mut i32).cast(),
                0,
            )
        };
        return succeeded == 0 || enabled == 0;
    }

    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("defaults")
            .args(["read", "com.apple.universalaccess", "reduceMotion"])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .is_some_and(|value| matches!(value.trim(), "1" | "true" | "YES"));
    }

    #[cfg(target_os = "linux")]
    {
        return std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "enable-animations"])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .is_some_and(|value| value.trim() == "false");
    }

    #[allow(unreachable_code)]
    false
}

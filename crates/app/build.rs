use base64::Engine as _;
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=../../assets/flowspire.ico.base64");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    let icon = base64::engine::general_purpose::STANDARD
        .decode(include_str!("../../assets/flowspire.ico.base64").trim())
        .expect("Flowspire icon must be valid base64");

    let icon_path = out_dir.join("flowspire.ico");
    fs::write(&icon_path, icon).expect("failed to write Flowspire icon");

    let icon_path = icon_path.to_string_lossy().replace('\\', "/");
    let resource_path = out_dir.join("Flowspire.rc");
    let resource = format!(
        r#"1 ICON "{}"

VS_VERSION_INFO VERSIONINFO
 FILEVERSION 0,1,0,0
 PRODUCTVERSION 0,1,0,0
 FILEFLAGSMASK 0x3fL
 FILEFLAGS 0
 FILEOS 0x40004L
 FILETYPE 0x1L
 FILESUBTYPE 0
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "Flowspire\0"
            VALUE "FileDescription", "Flowspire\0"
            VALUE "InternalName", "Flowspire\0"
            VALUE "OriginalFilename", "Flowspire.exe\0"
            VALUE "ProductName", "Flowspire\0"
            VALUE "ProductVersion", "0.1.0\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#,
        icon_path
    );
    fs::write(&resource_path, resource).expect("failed to write Flowspire Windows resources");

    embed_resource::compile(&resource_path, embed_resource::NONE)
        .manifest_optional()
        .expect("failed to embed Flowspire Windows resources");
}

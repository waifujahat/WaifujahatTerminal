/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Build / Windows resources
 * Purpose: Embeds the application icon and Cargo identity metadata
 */

use std::{env, io};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/icons/ICONTERMINAL.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut sumber_daya = winresource::WindowsResource::new();
        sumber_daya
            .set_icon("assets/icons/ICONTERMINAL.ico")
            .compile()?;
    }
    Ok(())
}

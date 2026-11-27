//! sigma-efi — SigmaOS EFI boot manager CLI
#![forbid(unsafe_code)]

fn main() {
    eprintln!("sigma-efi: SigmaOS unified EFI boot manager");
    eprintln!("Usage: sigma-efi <add|remove|set-active|list> [label] [path] [cmdline]");
}

# AGENTS — SigmaOS-efi-boot

- `#![forbid(unsafe_code)]` on all Rust files.
- Never allow removing the active entry without first switching active to another.
- cargo test --offline before every commit.
- Keep BootEntry serde-serializable for EFI variable persistence.

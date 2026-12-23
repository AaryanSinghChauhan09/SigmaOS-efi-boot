# AGENTS — SigmaOS-efi-boot

- `#![forbid(unsafe_code)]` on all Rust files.
- Never allow removing the active entry without first switching active to another.
- cargo test --offline before every commit.
- Keep BootEntry serde-serializable for EFI variable persistence.

## Repository Skill

- Read `.agents/skills/sigmaos-efi-boot-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.

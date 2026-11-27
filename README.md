# SigmaOS-efi-boot

**Unified EFI boot entry manager with generation-aware ordering.**

Maintains a list of `BootEntry` records (label + EFI path + cmdline).
Exactly one entry is active at boot. Integrates with SigmaOS rollback
generation management so older generations can be selected at boot time.

## See Also

- [SigmaOS-atomic-root](https://github.com/AaryanSinghChauhan09/SigmaOS-atomic-root)
- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback)
- [SigmaOS-initramfs](https://github.com/AaryanSinghChauhan09/SigmaOS-initramfs)

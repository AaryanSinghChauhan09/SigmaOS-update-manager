# SigmaOS-update-manager

System update orchestration for SigmaOS.

## Features

- **Update Strategies**: Full, security-only, kernel-only, packages-only
- **State Management**: Idle, checking, downloading, installing, verifying, completed, failed
- **Update History**: Track all updates with timestamps and package lists
- **Auto-Update**: Enable/disable automatic updates with cron-like scheduling
- **Observers**: Event notification system for update state changes
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/update-manager.json`

## CLI

```
sigmaos-update-manager start <strategy>           Start update (full/security/kernel/packages)
sigmaos-update-manager status                     Show current state
sigmaos-update-manager history                    Show update history
sigmaos-update-manager latest                     Show latest update
sigmaos-update-manager auto-update [true|false]    Enable/disable auto-update
sigmaos-update-manager auto-schedule <cron>        Set auto-update schedule
sigmaos-update-manager path                       Show state path
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-package-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-package-manager) — Package backend API with pacman and Debian-compatible APT adapters and a transaction engine.
- [SigmaOS-update](https://github.com/AaryanSinghChauhan09/SigmaOS-update) — Update notifier & apply (apt backend) — Update notifier & apply (apt backend)
- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback) — System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure

## Depends on

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management

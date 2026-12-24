# Working on NeoFlash

Start in the NeoFlash workspace root. Use [the delivery process and current checkpoint](docs/superpowers/README.md) to resume across tools. Read [PRODUCT.md](PRODUCT.md), the linked design and the active task in the plan. Check the actual files for partial work before resuming. The writer's latest explicit decisions take precedence over proposals.

## Shared working agreement

- Follow the documented Superpowers process. If those skills are unavailable, follow the written steps in the delivery process. Distinguish proposed designs, accepted decisions and verified software.
- Take one task at a time. Coordinate before editing files another session is changing. Preserve unfinished work. Never use the nested NEO checkout as NeoFlash's Git repository.
- Keep the application native Rust with Iced and cosmic-text. HTML in docs/design is for walkthroughs only. Keep reference/neo pinned and separate. Test on synthetic files and copies. Never modify a writer's original NEO library.
- Preserve English and Malayalam input, recovery and file safety. Check [terminology](docs/terminology.md) before changing labels. Use [parity](docs/parity.md) to track evidence. Cover generation is a proposal. Use static fixtures in design reviews and keep manuscripts and keys out of requests.
- For Rust changes, start with a failing regression. Run `./check.ps1` in PowerShell 7 and rebuild with `cargo build --release --locked` before asking the writer to test. Record any skipped checks and hands-on IME gaps. For documentation, verify links and claims against source.
- At each meaningful checkpoint, update the current checkpoint in docs/superpowers/README.md with the task ID, changed files, checks, pending decisions and next action. Tick only completed steps in the active plan. Keep the handoff usable without chat history.

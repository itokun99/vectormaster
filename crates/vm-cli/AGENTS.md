# vm-cli

Clap binary; subcommands Generate, Validate. Calls vm-core::bundle.

## STRUCTURE
```
src/main.rs   # Cli parse + dispatch
```

## COMMANDS
- build: `cargo build -p vm-cli`
- run: `cargo run -p vm-cli -- generate --family icons --count 50 --seed 42`
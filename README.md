# RUGrep

Rust `grep`. Minigrep-like cli.

```shell
cargo run -- ./demo.txt "somebody!"
```

or, case insensitive

```powershell
PS> $Env:IGNORE_CASE=1; cargo run -- ./demo.txt "somebody!"
```

remove persisted environment variable:

```powershell
PS> Remove-Item Env:IGNORE_CASE
```

```shell
IGNORE_CASE=1 cargo run -- ./demo.txt "somebody!"
```

# `std/ssh`

Remote command execution and file transfer over SSH/SCP (`BatchMode=yes`, `ConnectTimeout=10`) — works seamlessly with `~/.ssh/config`, `ssh-agent`, and Ed25519/RSA keys. Ideal for CI/CD deploy scripts, remote ETL triggers, and SFTP/SCP batch transfers.

```rust
import std/ssh;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `ssh::exec` | `(string, string) -> Result[string, string]` | Run a command on `target` (`user@host` or SSH alias) and return `stdout` |
| `ssh::upload` | `(string, string, string) -> Result[unit, string]` | Upload `local_path` to `target:remote_path` via SCP |
| `ssh::download` | `(string, string, string) -> Result[unit, string]` | Download `target:remote_path` to `local_path` via SCP |

## Example (Typed CI/CD Deploy)

```rust
import std/runner;
import std/ssh;

fn deploy(host: string) -> Result[unit, string] {
    ssh::upload(host, "target/release/app", "/opt/app/app")?;
    let out = runner::retry(3, 1000, || ssh::exec(host, "systemctl restart app && curl -sf localhost:8080/health"))?;
    println("Deploy OK: ${out}");
    return Ok();
}
```

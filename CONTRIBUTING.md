# Contributing

Thanks for taking a look. Bug reports and focused improvements are welcome.

This is my personal prompt, so its segment order, colors, character, username
alias, CLI-only architecture, and deliberately small configuration surface are
intentional. If you want a substantially different prompt or a general-purpose
configuration system, a fork is the best path—and exactly the kind of reuse this
public repository is meant to support.

Before opening a pull request:

1. Keep the change small, readable, and tied to observable behavior.
2. Add focused tests when they clarify non-trivial logic or prevent a likely
   regression.
3. Update user-facing documentation and `CHANGELOG.md` for interface changes.
4. Run the validation commands in the README.

Pull requests should explain the user-visible effect, the implementation
trade-off, and the commands used for validation. Representative prompt output is
helpful for rendering changes.

## CI and Nix

The flake checks are the source of truth for CI. Before opening a pull request,
evaluate every declared system and run the checks for your native system:

```bash
nix flake check --no-build --all-systems --show-trace
nix flake check --print-build-logs
```

GitHub Actions runs every flake check and the security advisory audit on a
self-hosted `x86_64-linux` runner, and builds the package and Home Manager
activation natively on `aarch64-linux` and `aarch64-darwin`. Pull requests from
forks run the `x86_64-linux` checks on a GitHub-hosted runner instead. Tagged
releases run the same checks before the release builds.

This project does not preserve backward compatibility by default. Flag breaking
changes explicitly and remove obsolete paths instead of adding compatibility
layers.

# Contributing

This is a personal project that I work on occasionally. Issues and pull requests
are welcome, but they may sit for a while, and I may not take every change.

For a larger change, open an [issue](https://github.com/johncreecy/hydrawise_exporter/issues)
first, so we can agree on the idea before you spend time on the code.

If something looks wrong in the metrics, include the output of `/metrics` and the
`statusschedule.php` response. Remove your API key, IDs and any names you would
rather not share.

For a security problem, do not open an issue. See [SECURITY.md](SECURITY.md).

## Before you send a change

```sh
cargo fmt --check
cargo clippy -- -D warnings
```

- Keep it small and focused, and written like the code around it.
- Try it against a real controller if it changes what is read or reported.
- Explain new or changed settings and metrics in the README.
- Read, understand and test the change before you send it.

## License

hydrawise_exporter is licensed under the [Apache License 2.0](LICENSE). A change
you send is licensed under it too.

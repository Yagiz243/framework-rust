# @NOM@

An app written with [P-Rust](https://github.com/Yagiz243/p-rust).

```
p-rust run web        # try it in the browser
p-rust run android    # install it on a connected phone or an emulator
p-rust run ios        # in the iPhone simulator, on a Mac
p-rust run windows    # in a window, on a PC
p-rust run linux      # in a window, on Linux
p-rust run mac        # in a window, on a Mac
p-rust build android  # build the APK
cargo test            # run the tests
```

- `src/lib.rs`: the whole app
- `Cargo.toml`: the name, the identifier and the icon colour, under `[package.metadata.p-rust]`
- `AGENTS.md`: the summary of P-Rust to give to an AI assistant

Without Android Studio: push this folder to GitHub. The **Actions** tab builds the APK on each push.

[Documentation](https://yagiz243.github.io/p-rust-docs/)

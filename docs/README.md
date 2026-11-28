# nurl-channel

[![build](https://github.com/MadMcCrow/nurl-channel/actions/workflows/cachix.yml/badge.svg)](https://github.com/MadMcCrow/nurl-channel/actions/workflows/cachix.yml)

nurl-channel is a pinning tool built around nurl that focuses on simplicity, written in Rust. It also aims at providing a sane way to provide a nixpkgs source for the `system` nixOS installation path (available since nixOS 26.05).

## usage 
you can run it by using `nix run github:MadMcCrow/nurl-channel -- [OPTIONS] <COMMAND>`

Commands:
 * `add`     add a new source
 * `check`   show which sources have a new version
 * `update`  fetch new versions and update output
 * `help`    print the help message

Options:
  * `-d, --target-dir <TARGET_DIR>`  export directory ( defaults to `NURL_CHANNEL_DIR`)
  * `-c, --manifest <MANIFEST>`     manifest, default to "manifest.json" inside the export directory ( defaults to `NURL_CHANNEL_MANIFEST`)
  * `-V, --version`                  Print version


## substituters
cached on cachix for x86_64-linux and MacOS

## nixOS module
we provide a nixOS module that automatically adds the substituter and a few helper functions

## License and contribution
[Licenced under MIT](./LICENSE.MD). Feel free to contribute through issues. Avoid purely LLM-generated contribution without any regard for the code design or the person making this app. try to be human.

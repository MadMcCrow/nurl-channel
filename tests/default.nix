# Flake-parts modules for tests
{ self, ... }: {
  perSystem =
    {
      pkgs,
      system,
      lib,
      ...
    }:
    let
      # what the tests need at runtime. nurl calls `nix` and `nix-prefetch-git`
      testTools = [
        self.packages.${system}.nurl-channel
        pkgs.nix
        pkgs.git
        pkgs.nix-prefetch-git
      ];
    in
    {
      # offline test : local git repo and local http server, runs in the check sandbox
      # `nix flake check` or `nix build .#checks.<system>.integration-local`
      checks = lib.mkIf false {
        integration-local =
          pkgs.runCommand "nurl-channel-integration-local"
            {
              nativeBuildInputs = testTools ++ [
                pkgs.python3
                pkgs.gnutar
                pkgs.xz
              ];
              NURL_CHANNEL_BIN = "nurl-channel";
              NIX_CONFIG = "experimental-features = nix-command flakes\nsandbox = false\nsubstituters =";
            }
            ''
              export HOME="$TMPDIR/home"
              mkdir -p "$HOME"
              # nix needs a writable store
              export NIX_REMOTE="local?root=$TMPDIR/nix-root"
              bash ${./.}/local.sh
              touch $out
            '';
      };

      # network test : full real test
      # `nix run .#nurl-channel-test`
      packages.nurl-channel-test = pkgs.writeShellApplication {
        name = "nurl-channel-test";
        runtimeInputs = testTools;
        text = ''
          export NURL_CHANNEL_BIN=nurl-channel
          export SSL_CERT_FILE=${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt
          export NIX_CONFIG="experimental-features = nix-command flakes"
          exec bash ${./.}/network.sh "$@"
        '';
      };
    };
}

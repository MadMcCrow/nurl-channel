# nixos module for adding nurl-channel as a program in the system;
{
  self,
  name,
  ...
}:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.${name}.package;
  basePackage = self.packages.${pkgs.stdenv.hostPlatform.system}.nurl-channel;
  # same binary, exposed under the alias name
  aliased =
    pkgs.runCommand "${name}-${cfg.alias}"
      {
        meta.mainProgram = cfg.alias;
      }
      ''
        mkdir -p $out/bin
        ln -s ${lib.getExe basePackage} $out/bin/${cfg.alias}
      '';
in
{
  # implementation
  config = lib.mkIf (config.${name}.enable && cfg.enable) {
    # whether linux or darwin, it's the same option :
    # https://nix-darwin.github.io/nix-darwin/manual/#opt-environment.systemPackages
    # https://search.nixos.org/options?channel=26.05&query=systemPackages&type=options
    environment.systemPackages = [
      (if cfg.alias == null then basePackage else aliased)
    ];
  };
}

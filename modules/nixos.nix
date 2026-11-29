# nixos module for adding nurl-channel as a program in the system;
top@{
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
  cfg = config.${name};
  inherit (self) cache;
in
{
  imports = map (x: lib.modules.importApply x top) [
    ./options.nix
    ./package.nix
  ];

  config = lib.mkIf cfg.enable {
    environment.systemPackages = [
      (if cfg.alias == null then basePackage else aliased)
    ];
    nix.settings = {
      extra-substituters = map (x: x.url) cache;
      extra-trusted-public-keys = map (x: x.public-key) cache;
    };
  };
}

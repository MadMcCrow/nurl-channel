# nix-darwin module for adding nurl-channel as a program in the system;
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
    nix.settings = {
      substituters = map (x: x.url) cache;
      trusted-public-keys = map (x: x.url) cache;
    };
  };
}

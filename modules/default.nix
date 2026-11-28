# Flake-parts modules for adding nurl-channel as a nixOS Module
{
  self,
  lib,
  ...
}:
let
  args = {
    inherit self;
    name = "nurl-channel";
  };
in
{
  flake = {
    nixosModules.default = _: {
      imports = [ (lib.modules.importApply ./nixos.nix args) ];
    };
    darwinModules.default = _: {
      imports = [ (lib.modules.importApply ./darwin.nix args) ];
    };
  };
}

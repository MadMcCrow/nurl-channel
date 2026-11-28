# Flake-parts modules for adding nurl-channel as a nixOS Module
<<<<<<< HEAD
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
  flake.nixosModules.default = _: {
    imports = [ (lib.modules.importApply ./nixos.nix args) ];
  };
  flake.darwinModules.default = _: {
    imports = [ (lib.modules.importApply ./darwin.nix args) ];
=======
{ self, ... }:
let
args = {
  inherit self;
};
in {
  flake.nixosModules = {
    default = _: {
      imports = [(lib.modules.importApply ./linux args)];
  };
  flake.darwinModules = {
    default = _: {
       imports = [(lib.modules.importApply ./darwin args)];
>>>>>>> e75bc01 (OS modules layout created)
  };
}

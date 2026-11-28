# Flake-parts modules for adding nurl-channel as a nixOS Module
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
  };
}

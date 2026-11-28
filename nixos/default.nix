# Flake-parts modules for adding nurl-channel as a nixOS Module
{ self, ... }: {
  flake.nixosModules = {
    default = _: {
      imports = [./module.nix];
  };
}

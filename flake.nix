# flake for building nurl-channel
{
  description = "nurl-channel is a pinning tool built on top of nurl";

  inputs = {
    # nixpkgs
    nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";
    # our bootstrap
    pastry = {
      url = "github:MadMcCrow/pastry";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
outputs = { pastry, ... }:
  pastry.lib.mkFlake {
      imports = builtins.attrValues pastry.flakeModules;
      pastry = {
        fmt.extraConfig.programs.rustfmt.enable = true;
        packages.paths = [
          ./nurl-channel.nix
        ];
      };
    };
}

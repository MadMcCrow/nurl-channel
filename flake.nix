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
    # crane to build rust with nix dependencies
    crane.url = "github:ipetkov/crane";
    # our nurl-lib fork
    nurl = {
      url = "github:MadMcCrow/nurl/nurl-lib";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
  outputs =
    inputs@{
      pastry,
      nurl,
      crane,
      ...
    }:
    pastry.lib.mkFlake inputs {
      imports = builtins.attrValues pastry.flakeModules;
      pastry = {
        fmt.extraConfig.programs.rustfmt.enable = true;
        packages = {
          paths = [
            ./nurl-channel.nix
          ];
          specialArgs = { pkgs, ... }: {
            craneLib = crane.mkLib pkgs;
            nurl-src = inputs.nurl;
          };
        };
      };
    };
}

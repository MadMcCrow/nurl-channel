# nixos module for adding nurl-channel as a program in the system;
{self, ... } :
{config, lib, pkgs, system, ...} :
let
  cfg = config.nurl-channel;
  nurl-channel = self.packages.${system}.nurl-channel;
in
{
  imports = [ ./service.nix ];
  options.nurl-channel = {
    enable = lib.mkEnableOption "add nurl-channel to your installation";
    alias = lib.mkOption {
      description = ''replace the long "nurl-channel" name, with an alias'';
      type = with lib.types; nullOr str;
      default = null;
    };
  };
  config = lib.mkIf cfg.enable {
    environment
  };
}

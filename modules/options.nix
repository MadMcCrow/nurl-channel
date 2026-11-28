# options.nix
# options, shared between macOS and linux
{ name, ... }:
{ lib, ... }:
let
  mkDisableOption = desc: lib.mkEnableOption desc // { default = true; };
in
{
  options.${name} = {
    enable = mkDisableOption "add ${name} support";
    package = {
      enable = mkDisableOption "${name} in systemPackages";
      alias = lib.mkOption {
        description = ''replace the long "${name}" name, with an alias'';
        type = with lib.types; nullOr str;
        default = null;
      };
    };
  };
}

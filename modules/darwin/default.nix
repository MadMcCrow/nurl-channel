# darwin module to add nurl-channel to a nix-darwin config
{self, ... } :
{system, ...} :
let
  nurl-channel = self.packages.${system}.nurl-channel;
in
{
  # TODO :
}

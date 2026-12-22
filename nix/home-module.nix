{
  config,
  lib,
  ...
}:
let
  cfg = config.programs.dotstate;
in
{
  # DotState writes ~/.config/dotstate/config.toml at runtime, so this module
  # only installs the package. Managing the file here would make it read-only.
  options.programs.dotstate = {
    enable = lib.mkEnableOption "dotstate, a terminal-based dotfile manager";

    package = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      description = "The dotstate package to use.";
    };
  };

  config = lib.mkIf cfg.enable {
    home.packages = lib.optional (cfg.package != null) cfg.package;
  };

  _class = "homeManager";
}

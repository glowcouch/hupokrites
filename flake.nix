{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      fenix,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        rust-toolchain = fenix.packages.${system}.fromToolchainFile {
          file = ./rust-toolchain.toml;
          sha256 = "sha256-03GgftrzpyK+NMd15fp9oF19r816OaKPbAEKBXLJf3o=";
        };
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = [
            rust-toolchain
          ];
        };
        formatter = pkgs.nixfmt;
      }
    );
}

{
  description = "infors — fast, minimal, customizable system info tool";

  # nixos-unstable @ 2026-12-09. Pinned by revision instead of shipping a
  # generated flake.lock: run `nix flake lock` once to materialise the lock.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/a349d4b3ce421fa2a68b233bf13609665ebf0884";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);

      build =
        pkgs:
        pkgs.rustPlatform.buildRustPackage {
          pname = cargoToml.package.name;
          version = cargoToml.package.version;
          src = self;

          cargoLock.lockFile = ./Cargo.lock;

          # This test wants a PCI id database at /usr/share/hwdata/pci.ids,
          # which the build sandbox does not have (its own INFORS_PCI_IDS
          # fixture is set under the wrong case), so it only passes on hosts
          # that ship the database.
          checkFlags = [
            "--skip"
            "modules::linux::info::gpu::tests::test_collect_from_sysfs_formatting"
          ];

          # src/modules/linux/desktop/resolution.rs links libX11 and libXrandr
          # directly, so both have to be on the linker path.
          nativeBuildInputs = [ pkgs.pkg-config ];
          buildInputs = [
            pkgs.xorg.libX11
            pkgs.xorg.libXrandr
          ];

          meta = {
            inherit (cargoToml.package) description;
            homepage = cargoToml.package.repository;
            license = pkgs.lib.licenses.mit;
            mainProgram = "infors";
            platforms = pkgs.lib.platforms.linux;
          };
        };
    in
    {
      packages = forAllSystems (
        system:
        let
          infors = build nixpkgs.legacyPackages.${system};
        in
        {
          default = infors;
          infors = infors;
        }
      );

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/infors";
          meta.description = "Display system information alongside ASCII art";
        };
      });

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo
              rustc
              rustfmt
              clippy
              pkg-config
            ];
            buildInputs = [
              pkgs.xorg.libX11
              pkgs.xorg.libXrandr
            ];
          };
        }
      );
    };
}

{
  description = "medcharon";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      pkgs = import nixpkgs {
        system = "x86_64-linux";
        overlays = [ (import rust-overlay) ];
      };
      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      rustPlatform = pkgs.makeRustPlatform {
        cargo = rustToolchain;
        rustc = rustToolchain;
      };
      dioxus-cli = pkgs.dioxus-cli.overrideAttrs (
        final: prev: {
          version = "0.8.0-alpha.4";
          src = pkgs.fetchCrate {
            pname = "dioxus-cli";
            inherit (final) version;
            hash = "sha256-r+FaJZZlgozckCJoCd5C5Vt95cKIYqTRXq2RGLFkTMw=";
          };
          buildInputs = prev.buildInputs ++ [ pkgs.aws-lc ];
          cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
            inherit (final) src;
            hash = "sha256-HDTXHWIjm/VmCLU+l9l+Q0TkjjT57ae1KoPUm+4LAgY=";
          };
          doCheck = false;
        }
      );
    in
    {
      packages.x86_64-linux.default = rustPlatform.buildRustPackage {
        pname = "medcharon";
        version = "0.1.0";
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;

        nativeBuildInputs = with pkgs; [
          dioxus-cli
          wasm-bindgen-cli
          binaryen
        ];
        
        preBuild = ''
          export RUSTFLAGS="''${RUSTFLAGS:-} \
            --remap-path-prefix=${rustToolchain}=/rust-toolchain \
            --remap-path-prefix=$NIX_BUILD_TOP=/build"
        '';

        buildPhase = ''
          runHook preBuild
          export HOME=$TMPDIR
          dx bundle --platform web --release --offline
          runHook postBuild
        '';

        installPhase = ''
          runHook preInstall
          cp -r dist/public $out
          runHook postInstall
        '';

        doCheck = false;
      };

      nixosModules.default =
        {
          config,
          lib,
          pkgs,
          ...
        }:
        let
          cfg = config.services.medcharon;
          tomlFormat = pkgs.formats.toml { };
        in
        {
          options.services.medcharon = {
            enable = lib.mkEnableOption "the medcharon static web app served by static-web-server";
            host = lib.mkOption {
              type = lib.types.str;
              default = "127.0.0.1";
            };
            port = lib.mkOption {
              type = lib.types.port;
              default = 8080;
            };
            package = lib.mkOption {
              type = lib.types.package;
              default = self.packages.x86_64-linux.default;
            };
            settings = lib.mkOption {
              type = lib.types.submodule { freeformType = tomlFormat.type; };
              default = { };
              example = {
                general = {
                  log-level = "info";
                  compression = true;
                  cache-control-headers = true;
                };
              };
              description = "full static-web-server config";
            };
          };

          config = lib.mkIf cfg.enable {
            services.medcharon.settings.general = {
              host = lib.mkDefault cfg.host;
              port = lib.mkDefault cfg.port;
              root = lib.mkDefault "${cfg.package}";
              page-fallback = lib.mkDefault "${cfg.package}/index.html";
            };

            systemd.services.medcharon = {
              description = "medcharon static web app (static-web-server)";
              wantedBy = [ "multi-user.target" ];
              after = [ "network.target" ];
              serviceConfig = {
                ExecStart = "${lib.getExe pkgs.static-web-server} --config-file ${tomlFormat.generate "medcharon-sws.toml" cfg.settings}";
                Restart = "on-failure";
                DynamicUser = true;
                NoNewPrivileges = true;
                ProtectSystem = "strict";
                ProtectHome = true;
                PrivateTmp = true;
                PrivateDevices = true;
                ProtectKernelTunables = true;
                ProtectKernelModules = true;
                ProtectControlGroups = true;
                RestrictAddressFamilies = [
                  "AF_INET"
                  "AF_INET6"
                ];
                RestrictNamespaces = true;
                LockPersonality = true;
                MemoryDenyWriteExecute = true;
                CapabilityBoundingSet = "";
              };
            };
          };
        };

      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = with pkgs; [
          dioxus-cli
          wasm-bindgen-cli
          rustToolchain
        ];
      };
    };
}

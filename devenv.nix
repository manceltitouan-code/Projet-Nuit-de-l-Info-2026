{ pkgs, ... }:

{
  languages.rust = {
    enable = true;
    channel = "stable";
    targets = [ "wasm32-unknown-unknown" ];
    components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" ];
  };

  packages = with pkgs; [
    dioxus-cli # fournit `dx`
    wasm-bindgen-cli
    binaryen # wasm-opt
    pkg-config
    openssl
    # deps desktop (webview)
    webkitgtk_4_1
    gtk3
    libsoup_3
    xdotool
    cargo-deny
  ];

  git-hooks.hooks = {
    # commit : rapide
    rustfmt.enable = true;
    typos.enable = true;
    check-merge-conflicts.enable = true;
    check-toml.enable = true;
    end-of-file-fixer.enable = true;
    trim-trailing-whitespace.enable = true;
    detect-private-keys.enable = true;

    # push : lent
    clippy = {
      enable = true;
      stages = [ "pre-push" ];
      settings = {
        denyWarnings = true;
        allFeatures = false; # évite d'activer web+desktop+server ensemble
      };
    };

    cargo-test = {
      enable = true;
      name = "cargo test";
      entry = "cargo test --workspace";
      files = "\\.rs$";
      pass_filenames = false;
      stages = [ "pre-push" ];
    };

    cargo-deny = {
      enable = true;
      name = "cargo deny";
      entry = "cargo deny check";
      files = "(Cargo\\.(toml|lock)|deny\\.toml)$";
      pass_filenames = false;
      stages = [ "pre-push" ];
    };
  };

  scripts = {
    # ---------- Lancement ----------
    web.exec = "dx serve --package web";
    desktop.exec = "dx serve --package desktop";
    web-run.exec = "dx run --release --package web";
    desktop-run.exec = "dx run --release --package desktop";

    # ---------- Build release ----------
    build-web.exec = "dx build --release --package web";
    build-desktop.exec = "dx build --release --package desktop";
    build-all.exec = ''
      set -e
      echo "Building Web"
      dx build --release --package web
      echo "Building Desktop"
      dx build --release --package desktop
    '';

    # ---------- Qualité ----------
    fmt-all.exec = "cargo fmt --all";
    lint.exec = "cargo clippy --workspace --all-targets -- -D warnings";
    test-all.exec = "cargo test --workspace";
    deny.exec = "cargo deny check";
    check.exec = ''
      set -e
      cargo fmt --all -- --check
      cargo clippy --workspace --all-targets -- -D warnings
      cargo test --workspace
      cargo deny check
    '';
    fix.exec = ''
      cargo fmt --all
      cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged
    '';

    # ---------- Nettoyage ----------
    clean-all.exec = "rm -rf target";
    clean-dx.exec = "rm -rf target/dx target/wasm-release target/server-release target/desktop-release";

    # ---------- Mesures (défis 1 et 2) ----------
    sizes.exec = ''
      web_dir=target/dx/web/release/web
      desktop_dir=target/dx/desktop/release

      echo "== Web : fichiers statiques (public) =="
      if [ -d "$web_dir/public" ]; then
        find "$web_dir/public" -type f -printf '%s %P\n' | sort -rn | numfmt --to=iec --field=1
        echo "Total brut : $(du -sh "$web_dir/public" | cut -f1)"
        echo "Total gzip : $(tar -cz -C "$web_dir/public" . | wc -c | numfmt --to=iec)"
      else
        echo "absent : lance build-web"
      fi

      echo
      echo "== Web : binaire serveur =="
      if [ -d "$web_dir" ]; then
        find "$web_dir" -maxdepth 1 -type f -printf '%s %P\n' | sort -rn | numfmt --to=iec --field=1
      else
        echo "absent : lance build-web"
      fi

      echo
      echo "== Desktop : fichiers > 100 Ko =="
      if [ -d "$desktop_dir" ]; then
        find "$desktop_dir" -type f -size +100k -printf '%s %P\n' | sort -rn | numfmt --to=iec --field=1
        echo "Total : $(du -sh "$desktop_dir" | cut -f1)"
      else
        echo "absent : lance build-desktop"
      fi
    '';
    curl-home.exec = "curl -sL --max-time 10 http://127.0.0.1:8080/";
    curl-path.exec = ''curl -sL --max-time 10 "http://127.0.0.1:8080/$1"'';
  };

  enterShell = ''
    echo "Commandes : web | desktop | check | fix | lint | fmt-all | build-all | sizes"
  '';
}

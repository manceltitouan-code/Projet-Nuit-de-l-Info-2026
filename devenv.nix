{ pkgs, ... }:

let
  webDir = "target/dx/web/release/web";
  desktopDir = "target/dx/desktop/release";

  # Sélectionne le wasm le plus récent et signale les restes d'anciens builds.
  findWasm = ''
    wasm=$(ls -t ${webDir}/public/assets/web_bg-*.wasm 2>/dev/null | head -n 1)
    if [ -z "$wasm" ]; then
      echo "absent : lance build-web"
      exit 1
    fi
    wasm_count=$(ls ${webDir}/public/assets/web_bg-*.wasm | wc -l)
    if [ "$wasm_count" -gt 1 ]; then
      echo "ATTENTION : $wasm_count fichiers wasm (anciens builds) : lance clean-web puis build-web"
    fi
  '';
in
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
    # qualité et mesures
    cargo-deny
    cargo-bloat
    cargo-machete
    twiggy
    ripgrep
    # svg optimisation
    svgo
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

    svg-viewbox = {
      enable = true;
      name = "svg viewBox";
      entry = "svg-check";
      files = "\\.svg$";
      pass_filenames = false;
    };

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
    deps-check.exec = "cargo machete";
    check.exec = ''
      set -e
      cargo fmt --all -- --check
      cargo clippy --workspace --all-targets -- -D warnings
      cargo test --workspace
      cargo deny check
    '';
    audit.exec = ''
      set -e
      deps-check
      svg-check
    '';
    fix.exec = ''
      cargo fmt --all
      cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged
    '';

    # ---------- Nettoyage ----------
    # Léger : supprime seulement les bundles dx (garde les caches de compilation).
    clean-web.exec = "rm -rf target/dx/web";
    clean-desktop.exec = "rm -rf target/dx/desktop";
    # Moyen : tous les bundles + caches des profils dx (recompilation complète).
    clean-dx.exec = "rm -rf target/dx target/wasm-release target/server-release target/desktop-release";
    # Total.
    clean-all.exec = "rm -rf target";

    # ---------- Mesures (défis 1 et 2) ----------
    sizes.exec = ''
      echo "== Web : fichiers statiques (public) =="
      if [ -d "${webDir}/public" ]; then
        wasm_count=$(ls ${webDir}/public/assets/web_bg-*.wasm 2>/dev/null | wc -l)
        if [ "$wasm_count" -gt 1 ]; then
          echo "ATTENTION : $wasm_count fichiers wasm (anciens builds) : lance clean-web puis build-web"
        fi
        find "${webDir}/public" -type f -printf '%s %P\n' | sort -rn | numfmt --to=iec --field=1
        echo "Total brut : $(du -sh "${webDir}/public" | cut -f1)"
        echo "Total gzip : $(tar -cz -C "${webDir}/public" . | wc -c | numfmt --to=iec)"
      else
        echo "absent : lance build-web"
      fi

      echo
      echo "== Web : binaire serveur =="
      if [ -d "${webDir}" ]; then
        find "${webDir}" -maxdepth 1 -type f -printf '%s %P\n' | sort -rn | numfmt --to=iec --field=1
      else
        echo "absent : lance build-web"
      fi

      echo
      echo "== Desktop : fichiers > 100 Ko =="
      if [ -d "${desktopDir}" ]; then
        find "${desktopDir}" -type f -size +100k -printf '%s %P\n' | sort -rn | numfmt --to=iec --field=1
        echo "Total : $(du -sh "${desktopDir}" | cut -f1)"
      else
        echo "absent : lance build-desktop"
      fi
    '';

    wasm-top.exec = ''
      ${findWasm}
      twiggy top -n 25 "$wasm"
    '';

    wasm-check.exec = ''
      set -e
      ${findWasm}
      if twiggy top -n 100000 "$wasm" | grep -q "custom section '.debug"; then
        echo "FAIL : sections .debug_* presentes dans $wasm"
        echo "       verifie strip dans [profile.wasm-release] et debug dans Dioxus.toml"
        exit 1
      fi
      echo "OK   : aucune section de debug dans le wasm"
    '';

    budget.exec = ''
      set -e
      ${findWasm}

      wasm_max=$WASM_MAX_KB
      [ -n "$wasm_max" ] || wasm_max=650
      gz_max=$GZIP_MAX_KB
      [ -n "$gz_max" ] || gz_max=300
      srv_max=$SERVER_MAX_KB
      [ -n "$srv_max" ] || srv_max=3500

      wasm_kb=$(( $(stat -c %s "$wasm") / 1024 ))
      gz_kb=$(( $(tar -cz -C "${webDir}/public" . | wc -c) / 1024 ))
      srv_kb=$(( $(stat -c %s "${webDir}/server") / 1024 ))

      fail=0
      verdict() {
        if [ "$2" -le "$3" ]; then
          echo "OK   $1 : $2 Ko (max $3)"
        else
          echo "FAIL $1 : $2 Ko (max $3)"
          fail=1
        fi
      }
      verdict "wasm         " "$wasm_kb" "$wasm_max"
      verdict "statique gzip" "$gz_kb" "$gz_max"
      verdict "serveur      " "$srv_kb" "$srv_max"
      exit $fail
    '';

    svg-check.exec = ''
      missing=$(rg --files-without-match viewBox packages/ui/assets -g '*.svg' || true)
      if [ -n "$missing" ]; then
        echo "FAIL : SVG sans viewBox :"
        echo "$missing"
        exit 1
      fi
      echo "OK   : tous les SVG ont un viewBox"
    '';

    # Mesure fiable : nettoie le bundle web, reconstruit, puis vérifie tout.
    release-check.exec = ''
      set -e
      clean-web
      build-web
      wasm-check
      budget
      svg-check
    '';

    bloat-server.exec = "cargo bloat --profile server-release -p web --features server --crates -n 20";
    svgo-all.exec = "svgo -r -f packages/ui/assets/museum --config svgo.config.mjs --final-newline";

    # ---------- Tests terminal (défi 4) ----------
    curl-home.exec = "curl -sL --max-time 10 http://127.0.0.1:8080/";
    curl-path.exec = ''curl -sL --max-time 10 "http://127.0.0.1:8080/$1"'';
  };

  enterShell = ''
    echo "Dev       : web | desktop | check | fix | lint | fmt-all | audit"
    echo "Build     : build-web | build-desktop | build-all"
    echo "Mesures   : release-check | budget | sizes | wasm-check | wasm-top | svg-check | deps-check | svgo-all"
    echo "Nettoyage : clean-web (léger) | clean-desktop | clean-dx | clean-all"
  '';
}

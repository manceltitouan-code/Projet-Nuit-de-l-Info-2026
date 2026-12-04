{ pkgs, ... }:

let
  webDir = "target/dx/web/release/web";
  desktopDir = "target/dx/desktop/release";

  # Sélectionne le wasm le plus récent dans $wasm, ou échoue s'il est absent.
  findWasm = ''
    wasm=$(ls -t ${webDir}/public/assets/web_bg-*.wasm 2>/dev/null | head -n 1)
    if [ -z "$wasm" ]; then
      echo "absent : lance build"
      exit 1
    fi
    wasm_count=$(ls ${webDir}/public/assets/web_bg-*.wasm | wc -l)
    if [ "$wasm_count" -gt 1 ]; then
      echo "ATTENTION : $wasm_count fichiers wasm (anciens builds) : lance clean puis build"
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

  env.RUST_BACKTRACE = "1";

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
    # qualité et analyse de taille
    cargo-deny
    cargo-bloat
    cargo-machete
    twiggy
    ripgrep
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
    # ---------- Développer ----------
    web.exec = ''dx serve --package web "$@"'';
    desktop.exec = ''dx serve --package desktop "$@"'';
    tests.exec = ''cargo test --workspace "$@"'';

    # ---------- Qualité ----------
    check.exec = ''
      set -e
      cargo fmt --all -- --check
      cargo clippy --workspace --all-targets -- -D warnings
      cargo test --workspace
      cargo deny check
      cargo machete
      svg-check
    '';

    fix.exec = ''
      cargo fmt --all
      cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged
    '';

    # Utilisé par le hook de commit et par `check`.
    svg-check.exec = ''
      missing=$(rg --files-without-match viewBox packages/ui/assets -g '*.svg' || true)
      if [ -n "$missing" ]; then
        echo "FAIL : SVG sans viewBox :"
        echo "$missing"
        exit 1
      fi
      echo "OK   : tous les SVG ont un viewBox"
    '';

    # Optimise les SVG puis vérifie.
    svg.exec = ''
      set -e
      svgo -r -f packages/ui/assets/museum --config svgo.config.mjs --final-newline
      svg-check
    '';

    # ---------- Builder ----------
    build.exec = ''
      target=$1
      [ -n "$target" ] || target=web
      case "$target" in
        web) dx build --release --package web ;;
        desktop) dx build --release --package desktop ;;
        all)
          dx build --release --package web
          dx build --release --package desktop
          ;;
        *)
          echo "usage : build [web|desktop|all]"
          exit 1
          ;;
      esac
    '';

    # `clean` : bundles dx (garde les caches). `clean all` : tout le dossier target.
    clean.exec = ''
      if [ "$1" = "all" ]; then
        rm -rf target
      else
        rm -rf target/dx
      fi
    '';

    # ---------- Poids des binaires ----------
    # Rapport + verdict. Seuils en Ko : WASM_MAX_KB=600 sizes
    sizes.exec = ''
      ${findWasm}
      pub="${webDir}/public"

      wasm_max=$WASM_MAX_KB
      [ -n "$wasm_max" ] || wasm_max=650
      gz_max=$GZIP_MAX_KB
      [ -n "$gz_max" ] || gz_max=320
      srv_max=$SERVER_MAX_KB
      [ -n "$srv_max" ] || srv_max=3500

      echo "== Web : plus gros fichiers statiques =="
      find "$pub" -type f -printf '%s %P\n' | sort -rn | head -n 8 | numfmt --to=iec --field=1
      echo
      if [ -d "${desktopDir}" ]; then
        echo "== Desktop : fichiers > 100 Ko =="
        find "${desktopDir}" -type f -size +100k -printf '%s %P\n' | sort -rn | numfmt --to=iec --field=1
        echo
      fi

      wasm_kb=$(( $(stat -c %s "$wasm") / 1024 ))
      gz_kb=$(( $(tar -cz -C "$pub" . | wc -c) / 1024 ))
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
      echo "== Budgets =="
      verdict "wasm         " "$wasm_kb" "$wasm_max"
      verdict "statique gzip" "$gz_kb" "$gz_max"
      verdict "serveur      " "$srv_kb" "$srv_max"

      if twiggy top -n 100000 "$wasm" | grep -q "custom section '.debug"; then
        echo "FAIL debug    : sections .debug_* dans le wasm (vérifie strip dans [profile.wasm-release])"
        fail=1
      else
        echo "OK   debug    : aucune section de debug dans le wasm"
      fi
      exit $fail
    '';

    # Pourquoi ça pèse : why wasm | server | desktop | deps
    why.exec = ''
      target=$1
      [ -n "$target" ] || target=wasm
      case "$target" in
        wasm)
          ${findWasm}
          twiggy top -n 25 "$wasm"
          echo
          echo "Les entrées code[N] / data[N] sont anonymes (noms retirés par la release)."
          echo "Leviers : features Dioxus, dépendances (why deps), opt-level, données embarquées."
          ;;
        server)
          cargo bloat --profile server-release -p web --features server --crates -n 20
          ;;
        desktop)
          cargo bloat --profile desktop-release -p desktop --crates -n 20
          ;;
        deps)
          cargo tree -p web --depth 1
          echo
          echo "== Doublons de versions =="
          cargo tree --workspace --duplicates
          ;;
        *)
          echo "usage : why [wasm|server|desktop|deps]"
          exit 1
          ;;
      esac
    '';

    # Build de référence : nettoie, reconstruit le web, vérifie les budgets.
    ship.exec = ''
      set -e
      clean
      build web
      sizes
    '';

    # ---------- Défis 1 et 4 ----------
    # Mémoire du serveur (RSS en Ko, limite : 300 Mo).
    ram.exec = ''
      pids=$(pgrep -x server; pgrep -x web)
      if [ -z "$pids" ]; then
        echo "Aucun serveur lancé. Build puis lance : cd ${webDir} && ./server"
        exit 1
      fi
      list=$(echo $pids | tr ' ' ',')
      ps -o pid,rss,cmd -p "$list"
      ps -o rss= -p "$list" | awk '{s+=$1} END {printf "Total RSS : %.1f Mo (limite 300)\n", s/1024}'
    '';
    # Test terminal : term, term rooms, term quiz/1 ...
    term.exec = ''
      path=$(echo "$1" | sed 's|^/||')
      curl -sL --max-time 10 "http://127.0.0.1:8080/$path"
    '';
  };

  enterShell = ''
    echo "Dev     : web | desktop | tests | check | fix"
    echo "Build   : build [web|desktop|all] | ship | clean [all]"
    echo "Poids   : sizes | why [wasm|server|desktop|deps]"
    echo "Divers  : svg | term [chemin] | ram"
  '';
}

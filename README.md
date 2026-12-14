# Mini-AFL

Mini-AFL est un fuzzer greybox par mutation écrit en Rust, inspiré d’AFL. Il utilise un runtime C et l’instrumentation SanitizerCoverage de Clang.

## Compilation

### Prérequis

- Linux
- Rust et Cargo
- Clang avec AddressSanitizer et SanitizerCoverage

Depuis la racine du dépôt :

```bash
cargo build --release
sh scripts/build_targets.sh
```

Le fuzzer est généré dans `target/release/minifuzz` et la cible instrumentée dans `build/maze`.

## Utilisation

Lancer une campagne guidée par la couverture :

```bash
./target/release/minifuzz -i seeds/maze -o out -- ./build/maze @@
```

Lancer une campagne sans retour de couverture :

```bash
./target/release/minifuzz -i seeds/maze -o out-blind --no-feedback -- ./build/maze @@
```

| Option | Description |
| --- | --- |
| `-i` | Répertoire des graines initiales, contenant au moins un fichier |
| `-o` | Répertoire de sortie |
| `-s` | Graine du générateur pseudo-aléatoire (entier non signé sur 64 bits) |
| `--no-feedback` | Désactive l'enrichissement du corpus par la couverture |
| `--` | Sépare les options du fuzzer de la commande cible |
| `@@` | Argument remplacé par le chemin du fichier d'entrée temporaire |

Sans `-s`, la graine pseudo-aléatoire est choisie à partir de l'horloge et affichée au lancement. Une graine fixe facilite la reproduction des essais, sans garantir à elle seule une campagne identique.

Les statistiques sont affichées dans le terminal. La campagne se poursuit jusqu'à son interruption manuelle (`Ctrl+C`). Les crashs retenus sont sauvegardés dans le sous-répertoire `crashes/` du dossier de sortie.

## Rejouer un crash

La cible de démonstration `build/maze` contient un débordement de tas volontaire, déclenché par le préfixe `FUZZ!`.

Pour rejouer un crash sauvegardé :

```bash
ASAN_OPTIONS=abort_on_error=1:symbolize=1 ./build/maze 'out/crashes/id_000000,sig_06'
```

Adapter le nom du fichier à celui effectivement sauvegardé.


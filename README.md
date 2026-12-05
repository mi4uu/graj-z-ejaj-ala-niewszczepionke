# Graj z AI

Lokalny model AI (Unsloth Studio, LM Studio, Claude Desktop...) sam otwiera gry na [poki.com](https://poki.com), czyta zasady i gra w gry turowe: kółko i krzyżyk, warcaby, szachy, czwórki.

Jeden plik, bez Node.js, bez Pythona. Windows, macOS, Linux.

## Instalacja (dla każdego)

Najpierw zainstaluj i uruchom [Unsloth Studio](https://unsloth.ai) i załaduj model, który widzi obrazki (np. `unsloth/Qwen3.5-9B-GGUF` albo `unsloth/gemma-4-12b-it-GGUF`).

**Windows**: pobierz [`instaluj-windows.bat`](https://raw.githubusercontent.com/mi4uu/graj-z-ejaj-ala-niewszczepionke/main/instaluj-windows.bat) i kliknij go dwa razy.
Albo w PowerShell:

```powershell
irm https://raw.githubusercontent.com/mi4uu/graj-z-ejaj-ala-niewszczepionke/main/install.ps1 | iex
```

**macOS / Linux**: w Terminalu:

```sh
curl -fsSL https://raw.githubusercontent.com/mi4uu/graj-z-ejaj-ala-niewszczepionke/main/install.sh | sh
```

Instalator sam:

1. kopiuje `graj-mcp` do folderu programu,
2. pobiera [agent-browser](https://github.com/vercel-labs/agent-browser) (Vercel, Apache-2.0) i jego przeglądarkę Chrome dla AI (~150 MB, osobna, nie rusza Twojego Chrome),
3. instaluje skill `graj-gry-turowe` (`~/.agents/skills`),
4. wykrywa programy AI na komputerze i pyta (lista do zaznaczenia), gdzie dodać serwer MCP `graj`:
   Unsloth Studio (sam, bez hasła w aplikacji Desktop), LM Studio, Claude Desktop oraz agenci obsługiwani przez
   [agent-config](https://crates.io/crates/agent-config): Claude Code, Cursor, Codex, Copilot, Gemini/Antigravity, OpenCode,
   Cline, Windsurf, Kilo Code, Amp, Crush, Pi, Qwen Code, Hermes i inni (tam, gdzie się da, także skill).
   Istniejące ustawienia zostają, przy pierwszej zmianie pliku powstaje kopia `.bak`.

`graj-mcp detect` pokazuje, co instalator widzi na komputerze.

## Granie

W Unsloth: nowy czat, włącz **Tools** i MCP **graj**, napisz:

> @graj-gry-turowe zagraj w kółko i krzyżyk na poki i wygraj

Otworzy się okno przeglądarki, w którym AI gra. Możesz patrzeć.

## Narzędzia MCP

| Narzędzie | Co robi |
|---|---|
| `start_game(game)` | szuka gry na poki.com, otwiera ją, zwraca opis i zrzut planszy |
| `look()` | zrzut samej gry z czerwonymi numerami na wszystkim, co da się kliknąć |
| `click(target)` | klik po numerze, nazwie (`2-2`) albo `x,y`; zwraca nowy zrzut |
| `drag(from, to)` | przeciąga (karty, pionki), te same cele co `click` |
| `game_info()` | zasady, sterowanie i opis otwartej gry ze strony |
| `wait(seconds)` | czeka na ruch przeciwnika, zwraca nowy zrzut |
| `press_key`, `type_text` | klawiatura |
| `read_page()` | tekst strony (zasady, opis) |
| `find_games(query)`, `open_page(url)` | lista gier, dowolna strona |

Projekt jest pod słabe modele: mało narzędzi, strona nigdy się nie przewija (zrzut pokazuje tylko grę), każda akcja od razu zwraca nowy obraz, klik trafia w środek pola nawet przez nakładki gry, a gry bez przycisków (canvas) dostają żółtą siatkę A1, B2... (`click("C4")`). Kliki poza grą są odrzucane.

## Ustawienia (zmienne środowiskowe serwera MCP)

| Zmienna | Znaczenie |
|---|---|
| `GRAJ_CHROME=own` | użyj swojego otwartego Chrome zamiast osobnego okna (Chrome 144+ zapyta o zgodę) |
| `GRAJ_HEADLESS=1` | bez widocznego okna |
| `GRAJ_HOME` | inny folder instalacji |

Inne programy (LM Studio, Claude Desktop, Cursor): konfiguracja jest w `mcp.json` w folderze instalacji:
Windows `%LOCALAPPDATA%\graj-z-ai`, macOS `~/Library/Application Support/graj-z-ai`, Linux `~/.local/share/graj-z-ai`.

## Uwagi

- Unsloth Studio wyłącza lokalne narzędzia (MCP, sterowanie komputerem), gdy jest wystawiony na sieć (`-H 0.0.0.0`). Uruchamiaj go lokalnie.
- Windows SmartScreen może ostrzec o nieznanym programie: "Więcej informacji" -> "Uruchom mimo to".

## Dla deweloperów

```sh
cargo build --release
./target/release/graj-mcp call start_game '{"game":"tic tac toe"}'
UNSLOTH_API_KEY=sk-unsloth-... python3 scripts/unsloth_play_test.py   # pełny test z modelem w Unsloth
```

Wydanie: tag `v*` buduje binarki na wszystkie systemy (`.github/workflows/release.yml`).

Licencja: Apache-2.0.

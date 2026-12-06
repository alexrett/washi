---
title: Asistent Washi: úpravy poznámek vlastním AI nástrojem
description: Přes Claude Code, Codex, Gemini CLI nebo Ollama ve Washi poznámku vylepšíte, zkrátíte, přeložíte, shrnete nebo z ní uděláte prezentaci. Bez vlastní AI služby.
nav: Asistent
h1: Asistent
lead: Zeptejte se na poznámku, nebo ji nechte AI nástrojem vylepšit, zkrátit či přeložit. Washi používá nástroj, který už máte; vlastní AI službu nemá.
---

Asistent je v desktopové aplikaci na Macu, ve Windows a v Linuxu.

## Co potřebujete {#what-you-need}

Jeden z těchto nástrojů příkazové řádky, nainstalovaný a přihlášený v počítači:

| Nástroj | Kde ho získat |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), spouští modely přímo ve vašem počítači, offline |

Washi nástroj najde sám. Pokud žádný nenajde, asistent to oznámí; nainstalujte některý a Washi znovu otevřete. Pokud jich máte víc, vyberte v Nastavení → Asistent, nebo přes **Vybrat asistenta…** v nabídce asistenta.

Váš text putuje jen do zvoleného nástroje, pod vaším vlastním účtem. S Ollamou počítač neopustí.

## Otevření {#open-it}

<kbd>cmd-shift-a</kbd>, Zobrazení → Asistent, nebo tlačítko s jiskřičkami ve stavovém řádku. Otevře se vedle poznámky.

## Dotazy {#ask}

Napište otázku k poznámce a stiskněte <kbd>enter</kbd>, například:

- „Jaké otevřené otázky v tomto plánu zůstávají?“
- „Napiš tři názvy pro tento příspěvek.“
- „Není tón druhého odstavce příliš příkrý?“

**Zastavit** ukončí odpověď předčasně. **Vymazat konverzaci** začne znovu.

## Akce {#actions}

Chcete-li pracovat jen s částí textu, vyberte ji; když není nic vybráno, akce pracuje s celou poznámkou.

| Akce | Co dělá |
|---|---|
| Vylepšit | Jasnější, plynulejší formulace se stejným významem |
| Opravit gramatiku | Jen pravopis, gramatika a interpunkce |
| Zjednodušit | Kratší slova a věty |
| Kratší | Tytéž body méně slovy |
| Delší | Více podrobností a příkladů |
| Formálněji | Obchodní tón |
| Přátelštěji | Vřelejší, neformálnější tón |
| Uklidit formátování | Jednotné nadpisy, seznamy a mezery v Markdownu |
| Shrnout | Krátké shrnutí |
| Pokračovat v psaní | Navazuje tam, kde text končí |
| Přeložit… | Do jazyka, který vyberete |
| Do snímků | Udělá z textu [prezentaci](/docs/slides/) |

## Použití odpovědi {#use-the-answer}

Pod každou odpovědí jsou tlačítka, která se k ní hodí:

- **Nahradit** dá výsledek akce místo výběru nebo poznámky.
- **Vložit za** ho přidá za text, pro **Pokračovat v psaní**.
- **Otevřít v novém panelu** ho dá do nové poznámky, jako to dělá **Do snímků** se svou prezentací.
- **Vložit** vloží odpověď na otázku na místo kurzoru, nebo místo výběru.
- **Kopírovat** ji zkopíruje.

Jedno <kbd>cmd-z</kbd> vrátí, co asistent změnil. Úpravy fungují ve formátovaném zobrazení, ne v režimu zdroje.

Pokud jste text změnili, zatímco asistent pracoval, Washi ho nenahradí; odpověď si místo toho zkopírujte.

## Výběr modelu {#choose-a-model}

Nastavení → Asistent → **Model pro …** přijímá název modelu pro každý nástroj, například `sonnet` pro Claude Code nebo `llama3.2` pro Ollamu. Nechte pole prázdné pro výchozí model nástroje.

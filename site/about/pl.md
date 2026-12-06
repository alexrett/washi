---
title: O Washi — darmowy edytor Markdown na każde urządzenie
description: Po co powstał Washi, co obiecuje, jak jest zbudowany w Rust na GPUI i co dalej. Za darmo na pięciu platformach, otwarty kod, bez śledzenia.
nav: O projekcie
h1: O Washi
lead: Edytor Markdown, jakiego chciałem dla siebie: na każdym moim urządzeniu, za darmo i bez zakładania konta.
---

## Dlaczego go zrobiłem {#why}

Przez lata używałem Typory i w większości byłem zadowolony. Potem zadałem sobie pytanie, czy daje mi wszystko, czego potrzebuję, i odpowiedź brzmiała „nie”, dwa razy.

- Chciałem mieć ten sam edytor na telefonie, a Typora nie ma aplikacji mobilnej.
- Licencja działa na trzech urządzeniach. Żeby dodać nowe, trzeba zrezygnować z któregoś z nich. I właściwie dlaczego edytor tekstu miałby w ogóle kosztować?

Są oczywiście inne edytory. Obsidian jest dobry, ale synchronizacja i publikowanie to [płatne usługi](/obsidian-alternative/). Chyba każdy napisał już własny edytor, ale te, które wypróbowałem, były płatne albo brakowało w nich czegoś, z czego korzystam codziennie.

Więc napisałem Washi. To w nim teraz codziennie piszę.

## Co obiecuje Washi {#promises}

- **Za darmo, na każdej platformie.** Mac, Windows, Linux, iPhone i iPad oraz Android. Bez okresu próbnego, płatnych planów i kluczy licencyjnych. To nie stanie się produktem komercyjnym.
- **Twoje notatki to zwykłe pliki.** Każda notatka to plik `.md` w wybranym przez ciebie folderze. Otworzy je każdy inny edytor, dziś i za dwadzieścia lat.
- **Bez konta i śledzenia.** Żadnej telemetrii, analityki ani reklam. Aplikacja łączy się z siecią tylko wtedy, gdy o to poprosisz: żeby zsynchronizować przez Git, pokazać obraz z internetu, do którego prowadzi link w notatce, albo pobrać Pandoc.
- **Bez automatycznych aktualizacji.** Nowe wersje przychodzą ze sklepu, z Homebrew lub z GitHuba wtedy, gdy sam zdecydujesz je zainstalować.
- **Otwarty kod.** Kod jest na [GitHubie](https://github.com/alexrett/washi). Jeśli nie ufasz gotowej wersji, zbuduj ją sam.

## Co potrafi {#features}

- Markdown, który już podczas pisania wygląda jak gotowy tekst: tabele, listy zadań, kod z podświetlaniem, przypisy, linki między notatkami. Jeden klawisz przełącza na tekst źródłowy.
- Wzory w LaTeX i diagramy Mermaid rysowane prosto w notatce.
- Eksport do PDF, Word, HTML, EPUB i LaTeX.
- Sprawdzanie pisowni twojego własnego systemu, w twoich językach.
- Proste slajdy pisane w Markdown, w stylu [Marp](https://marp.app/).
- Asystent, który korzysta z narzędzia AI, które już masz, takiego jak Claude Code, Codex, Gemini CLI czy Ollama, prosto w aplikacji na komputer. Washi nie ma własnej usługi AI.
- Niewiele rozpraszaczy: prawie wszystko ma skrót klawiszowy, jest tryb skupienia i tryb maszyny do pisania, a rozmiar tekstu zmienia się jednym skrótem.
- Jasny i ciemny schemat kolorów oraz własne motywy.
- Nic nie trzeba zapisywać ręcznie. Zacznij pisać, a notatka jest już przechowywana w aplikacji, dopóki nie dasz jej miejsca na dysku, tak jak w Sublime Text.
- Trzy sposoby, żeby mieć notatki na kilku urządzeniach:
  - wyślij notatkę przez dowolną aplikację na urządzeniu;
  - trzymaj folder w iCloud Drive, Dropbox, OneDrive lub innej synchronizacji folderów;
  - synchronizuj przez Git. Git jest wbudowany w aplikacje na telefon i tablet. Na komputerze Washi korzysta z twojego Gita, z pomocnikiem w aplikacji.
- W przygotowaniu: układ dla składanego iPhone Duo.

Wszystko jest opisane krok po kroku w [przewodniku](/docs/).

## Jak jest zbudowany {#how}

Washi jest napisany w języku Rust i sam rysuje swój interfejs za pomocą [GPUI](https://www.gpui.rs/), frameworka, na którym zbudowany jest edytor [Zed](https://zed.dev/). W środku nie ma strony internetowej: uruchamia się szybko i pozostaje lekki.

Jeden kod obsługuje wszystkie pięć platform. GPUI działa na Macu, Windowsie i Linuksie; na iPhone’a, iPada i Androida Washi ma własne porty. Interfejs jest przetłumaczony na 34 języki, tak samo jak ta strona.

Pierwszą linijkę napisałem 29 listopada 2026 roku i tego samego dnia wyszła wersja 1.0. W pierwszym tygodniu Washi miał 14 wydań. Większość kodu powstała razem z asystentem AI do programowania: każdy szanujący się programista musi kiedyś napisać edytor tekstu, a to jest mój.

Każde wydanie jest budowane na wszystkie pięć platform na darmowych maszynach GitHuba. To trwa, więc wydania będą się pojawiać co dwa–cztery tygodnie.

## Co dalej {#next}

- Mniejsze aplikacje: w buildach wciąż jest dużo informacji do debugowania.
- Szybsze otwieranie dużych plików.
- Dopracowanie na każdej platformie. Najwięcej testuję na Macu i iPhonie; Windows, Linux i Android działają, ale wymagają więcej uwagi.
- Ogólnie lepsze wrażenia, w drobnych szczegółach.
- Więcej testów automatycznych na każdej platformie.

## Podziękowania {#thanks}

Washi nie istniałby bez zespołu i społeczności Zed oraz ich GPUI. Opiera się też na [Typst](https://typst.app/) do PDF i slajdów, RaTeX do wzorów, merman do Mermaid, cosmic-text do tekstu, syntect i tree-sitter do podświetlania kodu, libgit2 do Gita na telefonach, [Pandoc](https://pandoc.org/) do EPUB i LaTeX oraz wielu innych projektach open source.

## Dołącz {#join}

Jeśli taki sposób robienia rzeczy jest ci bliski, witaj. Używaj Washi, [zgłaszaj problemy i pomysły](https://github.com/alexrett/washi/issues) i wysyłaj zmiany na [GitHubie](https://github.com/alexrett/washi). Pisanie tekstu powinno być wygodne, na każdym urządzeniu, i darmowe.

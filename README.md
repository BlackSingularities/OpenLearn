# Open Learn

Modele 3D prawdziwych rzeczy rozbierane na części krok po kroku – zobacz, jak działają.
Natywny program na Windows napisany w Ruście: własny renderer (wgpu), interfejs egui w stylu programu GRAŃ,
modele budowane z równań, a lekcje zapisane jako dane w kodzie.

## Instalacja

Pobierz `OpenLearn-Setup-<wersja>.exe` z [wydań](https://github.com/BlackSingularities/OpenLearn/releases) i uruchom
(Windows 10/11, 64-bit). Instalator dodaje skróty w menu Start i na pulpicie; program odinstalujesz z Ustawień systemu.

## Modele

| model | stan |
| --- | --- |
| Samolot pasażerski – Airbus A320ceo (CFM56-5B) | budowany od nowa etapami; ostatnia wersja z A350-1000 jest pod tagiem `a350-final` |
| Wulkan, elektrownie (wiatrowa, jądrowa, wodna, węglowa), komputer osobisty, router Wi-Fi | w drodze do wersji natywnej |

## Obsługa

| | |
| --- | --- |
| lewy przycisk + przeciągnięcie | obrót kamery |
| prawy przycisk + przeciągnięcie | przesuwanie |
| kółko | zbliżenie |
| kliknięcie punktu z ikoną | rozdział o tym, jak coś działa |
| kliknięcie części | podzespół z podpisami wszystkich części |
| kliknięcie podpisu | zbliżenie części i jej opis (ponownie albo Esc – powrót) |
| ← → | poprzedni i następny scenariusz rozdziału |
| Esc / Home | wstecz / cały model |
| Ctrl+K | wyszukiwarka we wszystkich lekcjach |
| F1 / F11 | pomoc / pełny ekran |

## Budowa programu

| ścieżka | zawartość |
| --- | --- |
| `src/lesson.rs` | model danych lekcji: temat → podzespoły z podpisami i rozdziały ze scenariuszami, kontrolki, zapis tekstu (`**pogrubienie**`, `[[podzespół]]`, wyliczenia `- `) |
| `src/topics/` | treść modeli (`a320.rs` – A320, `a320_scen.rs` – podział scenariuszy na rozdziały i ich punkty na samolocie) i rejestr `all()` |
| `src/model/a320.rs` | geometria A320 z równań, części do klikania, węzły ruchome |
| `src/anim.rs` | animacje scenariuszy z opisami w dymku |
| `src/render/` | renderer wgpu: mapa cieni, MSAA ×4, odwrócona głębia, niebo, płyta lotniska, szyby |
| `src/camera.rs` | kamera z przelotami między ujęciami |
| `src/ui/` | strona główna, odtwarzacz lekcji, paleta Ctrl+K, motyw |

Nowy model: plik w `src/topics/` z funkcją `topic()`, wpis w `topics::all()`; geometria w `src/model/`.

## Kompilacja

```powershell
cargo test
cargo run --release
```

Zrzut ekranu bez obsługi myszy (dokumentacja): `OPENLEARN_SHOT=plik.png` i `OPENLEARN_AT=podzespół:0`
albo `rozdział:n` – scenariusz n od zera (`-:0` – widok całości, `home` – strona główna, `OPENLEARN_PLAY=<s>` – scenariusz od podanej sekundy).

## Wydania

Workflow `.github/workflows/build.yml`: każdy push to kontrolna kompilacja i testy; push na `main` z nową wersją
w `Cargo.toml` (brak tagu `v<wersja>`) buduje instalator NSIS (`build/openlearn.nsi`), tworzy tag i wydanie
z `OpenLearn-Setup-<wersja>.exe` i `latest.yml`. Opis wydania: `build/release-notes/<wersja>.md`.

Wersja 1.x (strona React/Three.js na redzikowski.com/openlearn) jest zakończona – jej kod jest w historii gita.

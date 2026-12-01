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
| Samolot pasażerski – Airbus A350-1000 | spacer dookoła i 7 modułów: kadłub, skrzydło, silnik, usterzenie, podwozie, światła, APU |
| Wulkan, elektrownie (wiatrowa, jądrowa, wodna, węglowa), komputer osobisty, router Wi-Fi | w drodze do wersji natywnej |

## Obsługa

| | |
| --- | --- |
| lewy przycisk + przeciągnięcie | obrót kamery |
| prawy przycisk + przeciągnięcie | przesuwanie |
| kółko | zbliżenie |
| kliknięcie części | moduł podzespołu (w widoku całości i na zakładce „0” modułu) |
| ← → | poprzednia i następna zakładka |
| Esc / Home | wstecz / cały model |
| Ctrl+K | wyszukiwarka we wszystkich lekcjach |
| F1 / F11 | pomoc / pełny ekran |

## Budowa programu

| ścieżka | zawartość |
| --- | --- |
| `src/lesson.rs` | model danych lekcji: temat → moduły → zakładki, kontrolki, zapis tekstu (`**pogrubienie**`, `[[moduł]]`, wyliczenia `- `) |
| `src/topics/` | treść modeli (`airliner.rs` – A350) i rejestr `all()` |
| `src/model/a350.rs` | geometria A350 z równań, części do klikania, węzły ruchome (sloty, klapy, spojlery, lotki, stery, wentylatory, podwozie, światła) |
| `src/anim.rs` | scenariusze zakładek z opisami w dymku |
| `src/render/` | renderer wgpu: mapa cieni, MSAA ×4, odwrócona głębia, niebo, płyta lotniska, szyby |
| `src/camera.rs` | kamera z przelotami między ujęciami |
| `src/ui/` | strona główna, odtwarzacz lekcji, paleta Ctrl+K, motyw |

Nowy model: plik w `src/topics/` z funkcją `topic()`, wpis w `topics::all()`; geometria w `src/model/`.

## Kompilacja

```powershell
cargo test
cargo run --release
```

Zrzut ekranu bez obsługi myszy (dokumentacja): `OPENLEARN_SHOT=plik.png` i `OPENLEARN_AT=moduł:zakładka`
(`-:0` – widok całości, `home` – strona główna, `OPENLEARN_PLAY=<s>` – scenariusz zakładki od podanej sekundy).

## Wydania

Workflow `.github/workflows/build.yml`: każdy push to kontrolna kompilacja i testy; push na `main` z nową wersją
w `Cargo.toml` (brak tagu `v<wersja>`) buduje instalator NSIS (`build/openlearn.nsi`), tworzy tag i wydanie
z `OpenLearn-Setup-<wersja>.exe` i `latest.yml`. Opis wydania: `build/release-notes/<wersja>.md`.

Wersja 1.x (strona React/Three.js na redzikowski.com/openlearn) jest zakończona – jej kod jest w historii gita.

# Źródła i licencje materiałów zewnętrznych

Open Learn 2.x nie zawiera siatek, tekstur ani kodu z cudzych modeli. Model Airbusa A350 jest budowany w kodzie
programu (`src/model/a350.rs`) z równań i liczb; poniżej – skąd pochodzą liczby zmierzone na modelach referencyjnych.

## Airbus A350 – maska i szyby kokpitu

- **Skąd:** modele SketchUp „A359F” i „qantas a350-941” z 3D Warehouse, dostarczone przez właściciela projektu.
- **Co wykorzystano:** wyłącznie pomiary – obrysy szyb kokpitu (`CK_PANES`) w `src/model/a350.rs`; ramki wokół szyb są z nich wyliczane w kodzie.

## Proporcje zmierzone na modelach referencyjnych

Obrys nosa, proporcje owiewek prowadnic klap i gondoli silnika zostały zmierzone na modelach STL A350-900/-1000
dostarczonych przez właściciela projektu i przepisane na parametry geometrii w kodzie (bez kopiowania siatek).
Prześwity i położenie oczu pilota – według dokumentacji lotniskowej Airbusa (Aircraft Characteristics A350).

## Pismo i ikony

- Ikony: [Phosphor Icons](https://phosphoricons.com) (MIT), przez bibliotekę `egui-phosphor`.
- Pismo: Segoe UI z systemu Windows (nie jest dołączone do programu).

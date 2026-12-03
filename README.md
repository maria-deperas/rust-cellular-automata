# Automaty komórkowe

Generyczny silnik automatów komórkowych w Rust z aplikacją terminalową.
Zaimplementowane automaty: Gra w życie, Brian's Brain, Mrówka Langtona
oraz dowolne reguły Life-like w notacji B/S.

## Uruchomienie

```
cargo run -- --rule life --width 40 -H 20 --edge wrap --steps 100 --delay 200
cargo run -- --rule life --pattern patterns/pulsar.txt -w 20 -H 20
cargo test
```

Opcje: `--rule` (`life`, `brain`, `ant` albo reguła B/S, np. `B36/S23`),
`--pattern` (plik ze wzorcem), `--width`, `-H/--height`, `--edge` (`dead`, `wrap`),
`--steps`, `--delay` (ms), `--colour` (kolory), `--csv <plik>` (statystyki).

## Struktura projektu

Biblioteka (`src/lib.rs`):
- `cell.rs`: trait `Cell` (stan komórki, zamiana na znak i ze znaku)
- `rule.rs`: trait `Rule<C>` (sąsiedztwo i następny stan komórki)
- `neighbourhood.rs`: enum `Neighbourhood` (Moore, von Neumann) z przesunięciami sąsiadów
- `grid.rs`: `Grid<C>` i `EdgeMode` (Dead, Wrap): dostęp do komórek, krok symulacji,
  wklejanie wzorców, losowa siatka, `Display`
- `simulation.rs`: `Simulation<C, R>`: siatka, reguła i licznik pokoleń
- `pattern.rs`: parsowanie wzorca z tekstu i wczytywanie z pliku
- `error.rs`: enum `Error` (thiserror) ze wszystkimi błędami biblioteki
- `rules/`: automaty: `life.rs`, `brain.rs`, `langton.rs`, `lifelike.rs` (reguły B/S)
- `colour.rs`: kolory komórek w terminalu (ANSI)
- `analysis.rs`: wykrywanie cykli (układ stały / oscylator) i statystyki żywych komórek do CSV

Aplikacja (`src/main.rs`):
- `cli.rs`: argumenty wiersza poleceń (clap)
- `main.rs`: wybór automatu, siatka startowa, główna pętla i wypisywanie,
  błędy wypisywane na stderr z niezerowym kodem wyjścia

Wzorce przykładowe: folder `patterns/`.

## Funkcjonalności nieopisane w poleceniu

- Mrówka na czarnej komórce: `U`, `R`, `D`, `L` (góra, prawo, dół, lewo).
- Bez pliku ze wzorcem: losowa siatka z gęstością 30% (Life, Brian's Brain, reguły B/S),
  a dla mrówki jedna mrówka na środku zwrócona w górę.
- Numery linii i kolumn w błędach wzorca liczone są od 1, tak jak w edytorze tekstu.
- Domyślne wartości opcji: `life`, 40x20, `dead`, 100 kroków, 200 ms.

## Dodatek `rule_strings`: reguły w notacji B/S

`--rule` przyjmuje też dowolną regułę Life-like zapisaną jako `B.../S...`:
B to liczby żywych sąsiadów, przy których martwa komórka ożywa,
S to liczby, przy których żywa komórka przeżywa.
Przykłady: `B3/S23` (gra w życie), `B36/S23` (HighLife), `B2/S` (Seeds).

- litery `B` i `S` wielkie, najpierw B, części rozdziela `/`,
- cyfry tylko 0–8 (w sąsiedztwie Moore'a jest 8 sąsiadów), lista może być pusta (`B2/S`),
- zły napis kończy program błędem `Error::InvalidRule`, np.
  `Niepoprawna reguła 'B9/S23': niedozwolony znak '9'`.

Reguła używa komórek z gry w życie (`LifeCell`), więc działają z nią te same wzorce:

```
cargo run -- --rule B36/S23 -p patterns/highlife.txt -w 40 -H 24
cargo run -- --rule B2/S -p patterns/seeds.txt
```

- `highlife.txt`: replikator, który w HighLife tworzy swoje kopie,
- `seeds.txt`: krzyż, który w Seeds rozlewa się po siatce (nic nie przeżywa).

## Dodatek `colour`: kolorowe stany komórek

Z opcją `--colour` każda komórka wypisywana jest swoim znakiem w kolorze stanu
(sekwencje ANSI: `ESC[<kod>m` włącza kolor, `ESC[0m` go wyłącza).

| automat | stan | kolor |
|---|---|---|
| Gra w życie / reguły B/S | żywa | zielony |
| Brian's Brain | włączona | niebieski |
| Brian's Brain | umierająca | czerwony |
| Mrówka Langtona | mrówka | czerwony |
| Mrówka Langtona | czarne pole | szary |

Puste stany mają zwykły kolor terminala.

Kolory pochodzą z biblioteki: trait `Cell` ma metodę `colour()` z domyślną
implementacją zwracającą `None`, a każdy typ komórki nadpisuje ją u siebie.
`src/colour.rs` zawiera `TermColour` i opakowanie `Coloured(&grid)`, którego
`Display` wypisuje siatkę w kolorach. Aplikacja wybiera tylko, czy go użyć.

    cargo run -- --rule brain --colour

## Dodatek `analysis`: wykrywanie cykli i statystyki

W każdym pokoleniu aplikacja przekazuje siatkę do `Analysis` (`src/analysis.rs`).

**Wykrywanie cykli:** automat jest deterministyczny, więc jeśli siatka wygląda tak samo
jak w którymś wcześniejszym pokoleniu, od tego momentu wszystko się powtarza.
Każdy stan siatki (jako tekst z `Display`) trafia do wektora historii, a nowy stan
porównywany jest z poprzednimi. Wynik to enum `Cycle`:
- `StillLife { since }`: układ stały (okres 1), także wymarcie,
- `Oscillator { period, since }`: oscylator o okresie `period`.

Po wykryciu pod siatką wypisywane jest np. `wykryto: oscylator o okresie 3 (od pokolenia 0)`,
a jeśli do końca symulacji nic się nie powtórzy: `nie wykryto cyklu`.

**Statystyki:** z opcją `--csv <plik>` po symulacji zapisywany jest plik CSV
z liczbą żywych komórek (stan inny niż domyślny) w każdym pokoleniu:

    generation,live_cells
    0,48
    1,56

Błąd zapisu kończy program komunikatem i kodem wyjścia 1 (`Error::IoError`).

Przykłady:

    cargo run -- -p patterns/pulsar.txt -w 20 -H 20 --steps 10 --csv pulsar.csv

- `pulsar.txt`: oscylator o okresie 3

## Ulubiony moduł

Mój ulubiony moduł to `src/rules/langton.rs`. Najciekawsze było odwrócenie perspektywy:
komórka nie może przesunąć mrówki, więc sama sprawdza, czy mrówka któregoś sąsiada
wejdzie na nią (`incoming_ant`).

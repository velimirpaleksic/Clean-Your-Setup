# Paleksić Clean — kontekst projekta

## Svrha

Paleksić Clean je mali Windows alat za čišćenje tastature i miša bez iskopčavanja. Tokom ograničenog vremenskog perioda blokira odabrani uređaj, prikazuje odbrojavanje i vraća unos kada sesija završi ili se prekine.

Projekat je privatni alat za jednog korisnika. Nema naloge, društvene funkcije, monetizaciju, telemetriju ni mrežni runtime.

## Trenutno ponašanje

- Podržava Windows 10/11, 64-bit.
- Korisnik može odabrati tastaturu, miš ili oba uređaja.
- Dužine sesije: 1, 3, 5, 10, 15, 20 ili 30 minuta; podrazumijevano 5 minuta.
- Zvučni signal po završetku je opcionalan i podrazumijevano uključen.
- Tokom sesije prozor je uvijek iznad drugih prozora.
- Vidljiva uputstva za hitni prekid: držati `Esc` i kliknuti lijevim tasterom miša; alternativno `Ctrl + Alt + F12` kada je tastatura blokirana.
- Po završetku ili prekidu unos se vraća i hookovi se uklanjaju.
- Instalacija je po korisniku u `%LOCALAPPDATA%\Programs\Paleksic Clean`; ne traži administratorska prava.

## Dizajn

- Tamna površina i kartice: `#0B0B0B`, `#141414`, `#1D1D1D`, obrubi `#2A2A2A`.
- Tekst: `#F2F2F2`; grimizna `#981B1E` je samo akcent brenda.
- Manrope za naslove, Inter za kontrole i pomoćni tekst.
- Aplikacija nema veliki banner. Glavna svrha, odabir uređaja, trajanje i hitne kontrole su sadržaj ekrana.
- Tekst aplikacije je srpski latinicom. UTF-8 i dijakritici moraju ostati očuvani.

## Struktura

| Putanja | Namjena |
| --- | --- |
| `src/main.rs` | egui UI, stanje ekrana, timer, Windows hookovi i završni zvuk |
| `Cargo.toml` / `Cargo.lock` | Rust zavisnosti i zaključane verzije |
| `assets/fonts/` | Manrope, Inter i OFL licence |
| `assets/cleaning-finished.wav` | Zvuk koji se pušta po završetku |
| `assets/cleaning-finished.dat` | Pomoćni postojeći asset; trenutno nije direktno učitavan iz Rust koda |
| `assets/icon.svg` | Izvor ikone |
| `installer/PaleksicClean.nsi` | NSIS instalater i deinstalater po korisniku |
| `build-and-install.bat` | Lokalni release build, kreiranje NSIS instalatera ili direktna instalacija i pokretanje |
| `.github/workflows/` | Windows CI, artefakt i GitHub Release |

## Verzija i stanje

Rust paket i NSIS instalater trenutno nose verziju `0.1.0`; GitHub Release tag je `v0.1.0`. Promjena verzije mora biti usklađena u `Cargo.toml`, NSIS skripti, workflowima i imenima artefakata.

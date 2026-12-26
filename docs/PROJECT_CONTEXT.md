# Paleksić Clean — kontekst projekta

## Svrha

Paleksić Clean je Windows alat za čišćenje tastature i miša bez iskopčavanja. Privremeno blokira izabrane uređaje, prikazuje odbrojavanje i vraća unos kad sesija završi ili se prekine.

Aplikacija radi lokalno. Nema naloge, monetizaciju, telemetriju ni mrežni runtime.

## Trenutno ponašanje

- Podržava Windows 10/11, 64-bit.
- Korisnik može odabrati tastaturu, miš ili oba uređaja.
- Trajanje: 1, 3, 5, 10, 15, 20 ili 30 minuta; podrazumijevano je 5 minuta.
- Zvučno upozorenje po završetku je opcionalno i podrazumijevano uključeno.
- Tokom čišćenja prozor je uvijek iznad ostalih prozora.
- Vidljivo uputstvo za hitni prekid: drži `Esc` i klikni lijevim tasterom miša; alternativa je `Ctrl + Alt + F12`.
- Po završetku ili prekidu unos se vraća i hookovi se uklanjaju.
- Instalacija je po korisniku u `%LOCALAPPDATA%\Programs\Paleksic Clean`; ne traži administratorska prava.

## Dizajn

- Koristi paletu Paleksić vodiča: pozadine `#0B0B0B`, `#141414`, `#1D1D1D`; obrubi `#2A2A2A`; tekst `#F2F2F2`; grimizna `#981B1E`.
- Vodič se prati samo za boje. Raspored Paleksić Managementa se ne kopira; Clean ima sopstven, prepoznatljiv i vizuelno izražen dizajn.
- Početni ekran koristi upečatljiv naslov, malu ilustraciju tastature, velike klikabilne kartice za uređaje, jasno odvojene opcije trajanja, pregled izbora i uočljivo dugme za početak.
- Aktivni uređaji i napredak čišćenja koriste grimiznu kao fokusni akcenat. Kontrast, aktivno stanje i interakcije moraju se jasno vidjeti.
- Tokom čišćenja prikazati veliki tajmer i jasno uputstvo za prekid: drži `Esc` i klikni lijevim tasterom miša; alternativa je `Ctrl + Alt + F12`.
- Nema velikog bannera. Tekst aplikacije je srpski latinicom; UTF-8 i slova č, ć, ž, š i đ moraju ostati očuvani.

## Struktura

| Putanja | Namjena |
| --- | --- |
| `src/main.rs` | egui UI, stanje ekrana, tajmer, Windows hookovi i zvuk |
| `Cargo.toml` / `Cargo.lock` | Rust zavisnosti i zaključane verzije |
| `assets/fonts/` | Manrope, Inter i OFL licence |
| `assets/cleaning-finished.wav` | Zvuk koji se pušta po završetku |
| `assets/cleaning-finished.dat` | Pomoćni postojeći asset; ne učitava se direktno iz Rust koda |
| `assets/icon.svg` | Izvor ikone |
| `installer/PaleksicClean.nsi` | NSIS instalater i deinstalater po korisniku |
| `build-and-install.bat` | Lokalni release build, NSIS instalater ili direktna instalacija |
| `.github/workflows/` | Windows CI, artefakt i GitHub Release |

## Verzija i stanje

Rust paket i NSIS instalater trenutno nose verziju `0.1.0`; GitHub Release tag je `v0.1.0`. Promjena verzije mora biti usklađena u `Cargo.toml`, NSIS skripti, workflowima i imenima artefakata.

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
- Both emergency exits are always active, even when only the mouse or only the keyboard is selected: hold `Esc` and left-click, or tap `Esc` then left-click within 2 seconds; `Ctrl + Alt + F12` is the backup.
- The app becomes always-on-top on the same frame as Start and returns to normal after the session.
- Install both low-level hooks before locking either device; if either exit hook cannot be installed, abort without starting or blocking input.
- Po završetku ili prekidu unos se vraća i hookovi se uklanjaju.
- Instalacija je po korisniku u `%LOCALAPPDATA%\Programs\Paleksic Clean`; ne traži administratorska prava.

## Dizajn

- Koristi paletu Paleksić vodiča: pozadine `#0B0B0B`, `#141414`, `#1D1D1D`; obrubi `#2A2A2A`; tekst `#F2F2F2`; grimizna `#981B1E`.
- Vodič se prati samo za boje. Raspored Paleksić Managementa se ne kopira; Clean ima sopstven, prepoznatljiv i vizuelno izražen dizajn.
- Visual guidance follows Anthropic frontend-design: https://github.com/anthropics/skills/tree/main/skills/frontend-design. Choose a distinct layout for the actual task, not a generic SaaS/dashboard template.
- Avoid stacks of repeated rounded cards, all-caps eyebrow labels, decorative step numbers, arrows on buttons, and metadata joined with dots.
- Make the keyboard and temporary device lock the defining visual idea. Remove decoration that does not help the cleaning task.
- The setup view has a clear headline, device selection, duration choices, a concise selection summary, and an obvious start action.
- Aktivni uređaji i napredak čišćenja koriste grimiznu kao fokusni akcenat. Kontrast, aktivno stanje i interakcije moraju se jasno vidjeti.
- Tokom čišćenja prikazati veliki tajmer i jasno uputstvo za prekid: pritisni `Esc`, pa klikni lijevim tasterom miša u naredne 2 sekunde (ili drži `Esc` tokom klika); alternativa je `Ctrl + Alt + F12`.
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

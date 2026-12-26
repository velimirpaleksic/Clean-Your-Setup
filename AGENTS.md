# Upute za AI agente

## Prije izmjena

- Prvo pročitaj `docs/PROJECT_CONTEXT.md`, `docs/ARCHITECTURE.md` i `docs/BUILD_AND_RELEASE.md`.
- Provjeri postojeći kod i aktuelnu granu prije nego što mijenjaš ponašanje ili izdanje.
- Opiši korisniku šta mijenjaš kratko i jasno. Ne objavljuj vanjski sadržaj bez izričitog zahtjeva.

## O projektu

Paleksić Clean je privatni Windows alat za privremeno blokiranje tastature i/ili miša dok ih korisnik fizički čisti. Aplikacija je lokalna, za jednog korisnika, i ne treba postati servis ili javni proizvod.

## Pravila koja se ne smiju narušiti

- Čuvaj hitne izlaze: držanje `Esc` uz klik lijevim tasterom miša i `Ctrl + Alt + F12` kada je tastatura blokirana.
- Sesija uvijek mora imati vremensko ograničenje, a svaki izlaz mora vratiti unos i ukloniti aktivne Windows hookove.
- Prekid mora raditi i kada je blokiran samo miš, samo tastatura ili oboje. Upute za prekid moraju biti vidljive tokom sesije; oslanjanje samo na dugme u UI nije dovoljno.
- Dok čišćenje traje, prozor je iznad ostalih; po završetku, prekidu ili grešci vrati ga na normalni nivo.
- Ne dodaj telemetriju, mrežno ponašanje, korisničke naloge, servis u pozadini, upravljačke programe ni zahtjev za administratorom.
- Zadrži tamni Paleksić izgled, Manrope/Inter fontove i grimiznu boju samo kao akcent. Ne vraćaj hero/banner sliku u aplikaciju.
- Interfejs piši na srpskom latinicom. Očuvaj UTF-8 u fajlovima i tekstu; ne uklanjaj dijakritike pri izmjenama.

## Smjernice za kod

- Glavni kod je trenutno u `src/main.rs`; ne uvodi dodatne slojeve ili zavisnosti bez jasne potrebe.
- `run_session` radi u posebnoj niti. UI i nit sesije komuniciraju preko `mpsc` poruka; zastavice za hookove su `AtomicBool`.
- Svaku promjenu hookova pregledaj za sve kombinacije izbora uređaja i sve puteve izlaza.
- Ne predaj `target/`, privremene build fajlove ili generisani instalater u Git.
- Ažuriraj ove dokumente kada se promijene ponašanje, struktura, zavisnosti ili proces izdavanja.

## Build i GitHub

- Windows build: `cargo build --release`.
- Instalater: pokreni `build-and-install.bat`; traži Rust i NSIS.
- Push na `main` pokreće Windows build i workflow koji objavljuje/obnavlja GitHub Release `v0.1.0`. Tretiraj push na `main` kao objavu izdanja i radi ga samo kada korisnik traži upload ili release.
- Detalji su u `docs/BUILD_AND_RELEASE.md`.

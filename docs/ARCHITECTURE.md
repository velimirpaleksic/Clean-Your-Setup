# Arhitektura

## Glavni dijelovi

`src/main.rs` sadrži jednu eframe/egui aplikaciju i Windows implementaciju sesije.

- `CleanApp` čuva odabrane uređaje, trajanje, zvuk, trenutno stanje, početak sesije i komunikacioni kanal.
- `ScreenState` je jedan od `Ready`, `Running`, `Finished`, `Interrupted` ili `Error`.
- `SessionMessage` prenosi `Started`, `Finished`, `Interrupted` i `Failed` poruke iz niti sesije prema UI-ju.
- `run_session` instalira Windows low-level hookove, obrađuje poruke tokom odbrojavanja i uklanja hookove pri izlazu.
- `play_end_chime` koristi Windows `PlaySoundW` i uključeni WAV fajl.

## Tok sesije

1. UI pravi `SessionOptions` i pokreće `run_session` u posebnoj niti.
2. Sesija resetuje atomike, pa uključuje hookove i zastavice za izabrane uređaje.
3. Ako instalacija potrebnog hooka ne uspije, zastavice i već instalirani hookovi se očiste, a UI dobije `Failed` poruku.
4. Timer radi dok vrijeme ne istekne ili se ne postavi `STOP`.
5. Na svakom završnom putu sesija isključi blokiranje, ukloni hookove i pošalje rezultat UI-ju.

UI prima poruke u `receive_messages`. Dok je stanje `Running`, traži novo iscrtavanje za odbrojavanje. `ViewportCommand::WindowLevel` postavlja `AlwaysOnTop` samo tokom sesije, a po izlasku vraća `Normal`.

## Windows hookovi i prekid

Atomici su zajednički most između Windows callbackova i petlje sesije:

- `STOP`: prekida timer.
- `BLOCK_KEYS`: određuje blokiranje tastature.
- `BLOCK_MOUSE`: određuje blokiranje miša.
- `ESC_HELD`: prati držanje `Esc` čak i kada tastatura nije odabrana za blokiranje.
- `EMERGENCY_USED`: razlikuje hitni prekid od običnog isteka timera.

`keyboard_hook` prati pritisak i otpuštanje `Esc`. Ako je `BLOCK_KEYS` uključen, blokira ostale tipke osim `Ctrl + Alt + F12`, koji postavlja `STOP`.

`mouse_hook` uvijek provjerava lijevi klik dok je sesija aktivna. Ako je `Esc` zadržan, klik postavlja `STOP`, bez obzira na to koji je uređaj odabran za blokiranje. Miš se blokira samo kada je `BLOCK_MOUSE` uključen.

Sačuvaj obje putanje za hitni prekid i testiraj razdvojene slučajeve: samo tastatura, samo miš i oboje. UI instrukcije moraju odgovarati stvarnoj logici hookova.

## Ograničenja

- Izvan Windowsa `run_session` odmah prijavljuje da je podržan samo Windows 10 ili noviji.
- Hookovi se instaliraju u procesu aplikacije; nema drajvera ni administratorskog podizanja.
- Aplikacija nema bazu podataka ili trajno stanje korisnika.
- Runtime ne treba uvoditi mrežne pozive.

# Build, instalacija i izdavanje

## Lokalni build

Potrebno je:

- Windows 10/11, 64-bit.
- Rust stable i Cargo dostupni u `PATH`.
- NSIS dostupan kao `makensis.exe` ako želiš setup instalater; nije obavezan za direktnu instalaciju.

Za samo izvršnu datoteku:

```powershell
cargo build --release
```

Izlaz je `target/release/paleksic-clean.exe`.

Za build i pokretanje instalatera, dvaput klikni `build-and-install.bat` ili pokreni:

```powershell
.\build-and-install.bat
```

Skripta prvo pravi release build, zatim traži NSIS u uobičajenim putanjama i u `PATH`. Ako je pronađen, pravi `installer/Paleksic-Clean-Setup-0.1.0-x64.exe` i otvara instalater. Ako NSIS nedostaje, kopira izvršnu datoteku u korisnički `%LOCALAPPDATA%\Programs\Paleksic Clean`, pokuša napraviti Start meni i desktop prečice i pokrene aplikaciju. Ako Windows odbije pravljenje prečica, skripta upozori, ali nastavi s pokretanjem aplikacije. Ako Cargo build ne uspije, ne nastavlja na instalaciju.

NSIS instalater koristi korisnički direktorij `LOCALAPPDATA`, dodaje Start meni i desktop prečice i ne traži administratora.

## GitHub Actions

`.github/workflows/build.yml`:

- Pokreće se na pushu ili pull requestu prema `main` i ručno putem `workflow_dispatch`.
- Na `windows-latest` instalira Rust stable, radi `cargo build --release`, instalira NSIS i pakuje instalater.
- Uploada `paleksic-clean-windows-x64` artefakt.
- Na pushu na `main` objavljuje/obnavlja release `v0.1.0` sa instalaterom.

`.github/workflows/release.yml` je ručni workflow za build i objavu releasea.

**Važno:** push na `main` može promijeniti objavljeni GitHub Release i njegov instalater. Prije izdavanja uskladi verziju u `Cargo.toml`, `installer/PaleksicClean.nsi`, workflowima i README-u. Nemoj mijenjati tag ili objavljivati novu verziju ako korisnik traži samo lokalni pregled.

## Git higijena

- `target/` i generisani NSIS instalater su ignorisani putem `.gitignore`.
- Ne predaj build artefakte, temp fajlove ili cache.
- Predaj izvor, lockfile, dokumentaciju, workflowe, licence i potrebne runtime assete.

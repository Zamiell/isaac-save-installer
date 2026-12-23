# isaac-save-installer

This is a program that automatically installs a fully-unlocked save file for *[The Binding of Isaac: Rebirth](https://store.steampowered.com/app/250900/The_Binding_of_Isaac_Rebirth/)* and its DLCs.

It works on both **Windows** and **Linux**.

<br />

## Download

Download the latest release from [the releases page](https://github.com/Zamiell/isaac-save-installer/releases).

<br />

## Windows

Run the `.exe` file and follow the prompts.

<br />

## Linux

Run the program from a terminal as your normal user (not with `sudo`):

```sh
chmod +x isaac-save-installer-linux
./isaac-save-installer-linux
```

The installer finds your Steam installation and save files automatically. It supports:

- **Proton** (the only option for *Repentance* and *Repentance+*). Save data is in the game's Proton prefix, in any Steam library:<br />
  `~/.local/share/Steam/steamapps/compatdata/250900/pfx/drive_c/users/steamuser/Documents/My Games/Binding of Isaac <version>/`
- **The native Linux port** of *Rebirth*, *Afterbirth* and *Afterbirth+*:<br />
  `~/.local/share/binding of isaac <version>/`
- **Native Steam** (`~/.steam/steam`, `~/.local/share/Steam`) and **Flatpak Steam** (`~/.var/app/com.valvesoftware.Steam`).
- **Steam Cloud** saves in `<Steam>/userdata/<account id>/250900/remote/`.

It also checks the `savedatapath.txt` file in the game's installation directory, which is where the game writes down the location of its save data.

If it can't find your save directory (for example, you run the game in a custom Wine prefix), it asks for the path to your `log.txt` file. Make sure you have started and closed the game at least once so that the file exists.

<br />

## Building from source

Install [Rust](https://rustup.rs/), then:

```sh
./build.sh   # Release build in ./target/release/
./run.sh     # Debug build, then run it
./lint.sh    # Formatting, clippy and tests
```

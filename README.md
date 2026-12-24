# Lumkin

A pocket pet adventure for the M5Stack Cardputer ADV and the Playdate, written in Rust. A small moth-winged woodland creature wakes on a floating isle whose lamp has gone out, learns songs, makes friends in seven lands and grows up on the way.

![Lumkin in the meadow](site/pictures/meadow.png)

You can play it in the browser at <https://marcello.cellosoft.com/scratch/lumkin/>.

## What is where

| Folder | What it holds |
|---|---|
| `core` | The whole game: world, story, 3D drawing and music. No standard library, no memory allocation, no other crates. |
| `story` | `story.json`, the one place for the plot, the characters and everything they say. `core/build.rs` turns it into the game's tables. |
| `sim` | The game on a computer: a small server that shows it in the browser, and the tests. |
| `device` | The Cardputer version (ESP32-S3, 240x135 in color). |
| `playdate` | The Playdate version (400x240 in black and white). |
| `web`, `site` | The browser version and its website. |
| `tools` | Scripts to build, install, time and test all of it. |

## Trying it

```sh
cargo run --release -p lumkin-sim      # then open http://localhost:7878
```

The Cardputer version needs the `esp` Rust toolchain (`tools/deploy.sh build` builds it, `tools/deploy.sh` also installs it). The Playdate version needs the Playdate SDK and `arm-none-eabi-gcc` (`tools/playdate.sh`).

## Credits

Made by Marcello with Claude. The parts used from others are listed with their licenses in `site/notices.txt`; the motion sensor's setup data in `device/src/bmi270_config.rs` is Copyright (c) 2023 Bosch Sensortec GmbH, under the BSD 3-Clause license.

## License

The code is under the [MIT license](LICENSE). The story, characters, pictures and music are under [CC BY-NC-SA 4.0](LICENSE-STORY.md): share them with credit, but do not sell them.

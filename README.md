# Wordportrait

Rebuilds a photo out of words. Large words fill even areas, smaller ones fill in the
detail, and every word takes the colour of the area it covers.

<p align="center">
  <img src="docs/images/einstein.png" width="640" alt="Portrait of Albert Einstein, drawn only with the word Genius">
</p>

## About

The idea comes from Jeff Clark's
[Word Portrait](http://www.neoformix.com/2008/EinsteinWordPortrait.html), which shows
Albert Einstein drawn only with the word "Genius". In 2015, Fiete Botschen and I took it
as inspiration for a computer vision project at university. In 2018 I made that
algorithm much faster and published it as
[Artwork](https://github.com/ckreisl/artwork), written in C++.

Wordportrait is a new version of its word part, written in Rust. It comes with a desktop
application and a command line program.

The picture above uses the font
[28 Days Later](https://www.1001freefonts.com/28-days-later.font) and these settings:

```sh
wordportrait albert.jpg --text Genius --font "28 Days Later.ttf" \
    --detail 8 --scale 2 --start-size 0.06 --brighten 0.5 --min-contrast 20
```

It consists of 24,636 words. Runtime: 0.6 s on a laptop.

## What you can do with it

<table>
  <tr>
    <td width="33%"><img src="docs/images/tile-words.png" alt="Portrait drawn with the words Albert and Einstein"></td>
    <td width="33%"><img src="docs/images/tile-symbols.png" alt="Portrait drawn with the formula E=mc²"></td>
    <td width="33%"><img src="docs/images/tile-white.png" alt="Portrait drawn with dark words on white"></td>
  </tr>
  <tr>
    <td><b>Mix several words</b><br><code>--text Albert --text Einstein --weights 50,50</code></td>
    <td><b>Use symbols</b><br><code>--text "E=mc²"</code></td>
    <td><b>Draw on white</b><br><code>--background ffffff</code></td>
  </tr>
  <tr>
    <td><img src="docs/images/tile-earth.jpg" alt="The Earth, drawn in colour with the word Earth"></td>
    <td><img src="docs/images/tile-large.png" alt="Portrait with a few very large words"></td>
    <td><img src="docs/images/tile-print.png" alt="Close-up of an eye in which every word is readable"></td>
  </tr>
  <tr>
    <td><b>Keep the colours</b><br><code>--mode color</code></td>
    <td><b>Make words stand out</b><br><code>--start-size 0.2 --evenness-start 400</code></td>
    <td><b>Print it large</b> (close-up)<br><code>--scale 8</code></td>
  </tr>
</table>

Each picture names the option that matters most. All of them also use `--brighten 0.5`,
and most a higher `--detail`. Everything is available in the desktop application too.

You can also save how the portrait builds up, as a video or a GIF:

<p align="center">
  <img src="docs/images/zoom.gif" width="400" alt="Animation: the view pulls back from a single word until the whole portrait is visible">
</p>

This one uses the settings of the first picture and `--zoom -o portrait.mp4`. It was made
smaller and turned into a GIF for this page.

## Download

Get the latest version from the
[releases page](https://github.com/ckreisl/wordportrait/releases). Nothing else has to
be installed. Each release says which file you need and how to open it.

| System | Desktop application |
|---|---|
| Windows | `.zip` with both programs |
| macOS 11 or newer | `.dmg` |
| Linux | `.AppImage` |

For macOS and Linux, the command line program is a separate `.tar.gz` file.

## Desktop application

![The main window with the settings on the left and the portrait on the right](docs/images/gui.png)

Start the downloaded application, or run `make gui`. Open a photo, drop it onto the
window or take one with your webcam (on macOS from version 14). The portrait is drawn live and updates whenever you change a setting, and every
change can be undone.

<table>
  <tr>
    <td width="50%"><img src="docs/images/gui-compare.png" alt="Photo on the left and portrait on the right of a movable line"></td>
    <td width="50%"><img src="docs/images/gui-zoom.png" alt="The portrait enlarged until single words are readable"></td>
  </tr>
  <tr>
    <td><b>Compare</b> the photo and the portrait with a line that you can drag. "Show original" shows only the photo.</td>
    <td><b>Zoom</b> by scrolling, and drag to move. Double-click to see the whole image again.</td>
  </tr>
  <tr>
    <td><img src="docs/images/gui-balance.png" alt="Three words with their shares, in the light theme on a white background"></td>
    <td><img src="docs/images/gui-color.jpg" alt="The Earth, drawn in colour with three words"></td>
  </tr>
  <tr>
    <td><b>Balance words</b> to set how often each one appears. The theme can be light or dark.</td>
    <td><b>Colour</b> gives every word the colour of the photo. It is chosen automatically if the photo has colours.</td>
  </tr>
</table>

To use your own font, choose it in the settings or drop the file onto the window.

"Save as…" writes a PNG, JPEG or SVG file. Choose SVG for a vector graphic, which stays
sharp at any size. "Export animation…", the film icon next to it, writes an MP4 video or
a GIF that shows how the portrait builds up, also in the shape of a phone screen.

For large photos, switch off "Auto render": the portrait then changes only when you
press "Render".

Press F1 for all keyboard shortcuts. The theme and the size of the interface are in
the View menu.

## Command line

```sh
wordportrait photo.jpg --text Genius -o portrait.png
```

Photos can be PNG, JPEG, WebP, TIFF or BMP files. Photos with colours are drawn in colour, all
others in grey.

| Goal | Options |
|---|---|
| Several words | `--text light --text shadow` |
| Balanced words | `--text light --text shadow --weights 70,30` |
| Always grey, or always colour | `--mode grey`, `--mode color` |
| White background | `--background ffffff` |
| Your own font | `--font my-font.ttf` |
| Larger image for printing | `--scale 4` |
| Finer detail, up to 8 | `--detail 4` |
| Brighter words | `--brighten 0.5` |
| Vector graphic | `-o portrait.svg` |
| Animation | `-o portrait.gif` |
| Video for phones | `-o portrait.mp4 --frame-size phone` |
| Image and animation | `-o portrait.png -o portrait.gif` |
| Image after every pass | `--snapshots passes/` |

An animation shows how the portrait builds up from large to small words. `--duration` sets
the seconds until it is complete and `--hold` how long it then stays. `--boomerang` lets
the words disappear again, and `--style` changes the order in which they appear.
`--zoom` starts close to a large word and pulls back until the whole portrait is visible;
use it with `.mp4`, as a `.gif` gets very large. `--reveal` starts with the photo and fades
it out while the words appear.
`--frame-size` fits the portrait into a `phone` (9:16), `portrait` (4:5) or `square` frame.

Run `wordportrait --help` for all options. They can also be stored in a TOML
file, see [examples/settings.toml](examples/settings.toml). Command line options
take precedence over the file.

Short words fit in more places than long ones, so they appear more often when
you mix them. `--weights` sets how often each word should appear, with one number
per `--text`. The smallest words still fill gaps with whatever fits, so that the
picture stays complete. With very different lengths, the result therefore stays
short of the target; the program prints both. Scripts that need complex shaping, such as Arabic, are not
supported.

## How it works

<p align="center">
  <img src="docs/images/passes.gif" width="400" alt="Animation: the portrait appears pass by pass, from large to small words">
</p>

Before the first pass, the photo is enlarged by the `detail` factor so that small
words can follow fine shapes. Each pass then uses one font size, from large to small:

1. **Search:** find every box that is free, evenly coloured and different enough
   from the background. Running sums make the cost per position independent of the
   box size, and most positions are settled in groups. Each pass looks for up to 16
   different word sizes, the last one for 64, so long word lists are spread over the
   passes. This step runs on all processor cores.
2. **Layout:** go through these boxes from top left to bottom right and place a
   word wherever earlier words leave room. With weights, words that are ahead of their
   share wait, except in the last pass. This step runs in order, so the result
   is always the same.
3. **Draw:** paint the new words, on several cores if there is enough to draw.

## Build it yourself

You need [Rust](https://rustup.rs) 1.95 or newer. Without the desktop application,
1.88 is enough. The video encoder also needs a C++ compiler, and on Linux the webcam
support of the desktop application needs libclang (`libclang-dev` on Debian and Ubuntu). If `nasm` is installed as
well, it is about twice as fast on Intel and AMD processors.

```sh
make build
```

This creates `wordportrait` and `wordportrait-gui` in `target/release`.

## Code

| Path | Content |
|---|---|
| `crates/core` | The library. Knows nothing about files or user interfaces. |
| `crates/files` | Loads photos and fonts, saves artworks. |
| `crates/cli` | The `wordportrait` program. |
| `crates/gui` | The `wordportrait-gui` desktop application. |
| `packaging` | Scripts and files that turn the programs into downloads. |

User interfaces follow a render through the `RenderObserver` trait, which
receives the image after every pass and can cancel.

## Development

`make` lists all commands. Run `make hooks` once after cloning: from then on, every
commit is checked with `make check`. `make bench` runs the benchmarks.

The limits for files and functions are in `scripts/check-structure.sh` and
`clippy.toml`. The design rules are in [.claude/rules](.claude/rules).

### Releasing

1. Change `version` in `Cargo.toml`, run `make build` to update `Cargo.lock`, and
   commit both.
2. Push a tag with the same version: `git tag v0.2.0 && git push origin v0.2.0`.
3. GitHub runs the tests, builds all packages and creates a draft release. Check it on
   the releases page and publish it.

To try the packages without a release, start the "Release" workflow by hand on the
Actions page.

## Credits

Idea: Jeff Clark. Original algorithm, 2015: Christoph Schaan and Fiete Botschen.

Used in the pictures on this page:

- Portrait of Albert Einstein: Philippe Halsman, 1947, © Halsman Archive
- [The Blue Marble](https://commons.wikimedia.org/wiki/File:The_Earth_seen_from_Apollo_17.jpg):
  NASA, Apollo 17, public domain. The start screen of the desktop application shows it too
- [28 Days Later](https://www.1001freefonts.com/28-days-later.font) font: Jens R. Ziehn,
  free for personal use, not included in this project

## License

[MIT](LICENSE). The bundled DejaVu Sans Bold font has
[its own license](crates/core/assets/DejaVuSans-Bold.LICENSE.txt), and so does
[IBM Plex Sans](crates/gui/assets/IBMPlexSans.LICENSE.txt), the font of the desktop
application. The license does not cover the Einstein portrait and the pictures made from it.

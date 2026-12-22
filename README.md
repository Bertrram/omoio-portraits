# omoio-portraits

Reads the figure pictures out of your own copy of Skylanders Spyro's
Adventure, Giants, SWAP Force, Trap Team, SuperChargers or Imaginators, or of
Disney Infinity 1.0, so [Omoio](https://github.com/Bertrram/omoio)'s portal
and Infinity Base menus can show each figure as the game draws it. Omoio
downloads this program only when you ask for the pictures, and checks it
against a fingerprint before it runs.

It comes with no pictures and downloads none. Everything it writes comes from
the game files you already have: for a Wii U game, a `.wua` archive from
Cemu's Title Manager or an unpacked game folder; for a PS3 game, the game's
folder, the one that holds `PS3_GAME`; for a Wii game, its files as
Dolphin's own tool copies them out of the disc. It decrypts nothing.

## Use

```
omoio-portraits title <game.wua or game folder>
omoio-portraits pictures <game.wua or game folder> <folder>
omoio-portraits survey <game.wua or game folder> [<word>]
```

`title` prints the game's title id, a PS3 game's from its `PARAM.SFO`.
`pictures` writes one PNG per figure, named `<id>-<variant>.png` with the
variant as four hex digits. From Giants it writes every figure, magic item
and sidekick its Collection screen shows, the eight element symbols as
`element-<name>.png`, and the badge it shows for a Giant as
`class-giant.png`. From SWAP Force it also writes the element symbols and
the Swap Zone badge of each way a swapper moves as `movement-<name>.png`.
From Trap Team it writes every trap the same way as the figures, and each
villain as the Villain Vault shows it, in a trap (`villain-<number>.png`) and
out of one (`villain-<number>-loose.png`). A swapper's bottom gets its
top's picture, as the game shows a swapper by its top. From Spyro's Adventure it writes
each Skylander whole, as its versus screen shows them, the element symbols,
and the magic items it has pictures of, as it shows them on screen: on the
PS3 the four that came with the adventure packs. It prints
`progress <done> <of>` as it goes and `done <written>` at the end.

From SuperChargers it writes every toy its Collection screen shows, as the
game's own toy data names them: each vehicle (ids 3220 to 3241), SuperCharger
(3400 to 3428), trophy (3500 to 3503) and older figure, with every variant
the game knows. The ten element symbols are white shapes as for the other
games, the bolt it shows for a SuperCharger is `class-supercharger.png`, and
its Land, Sea and Sky symbols are white shapes for Omoio to colour,
`terrain-land.png`, `terrain-sea.png` and `terrain-sky.png`. A swapper's
bottom gets its top's picture, as the game shows a swapper by its top. The
figures of some variants carry a bit, 0x100, that the game's toy data has no
field for, so each variant's picture is written with that bit and without
it.

Spyro's Adventure on the PS3 and the Wii, Giants on the PS3, SWAP Force and
Trap Team on the PS3 and the Wii U, SuperChargers and Imaginators on the
Wii U, and Disney Infinity 1.0 and LEGO Dimensions on the PS3 are known so
far. SWAP Force and Trap Team give the same pictures from either.

`survey` is for working out a game that isn't known yet, and writes nothing.
It prints the game's title id, its files by kind, each archive with its size,
its format version and whether it opens here, and the pictures inside that
look like a menu's, with their size and pixel format. A file in the game's
own format that isn't a picture is told by the kinds of object it holds, and
one of a format version not read here is tried as the newest that is, which
the survey says. Long lists are cut short. Given a word, it prints only the
entries whose names hold that word, all of them, with the names of the
outside things each file points to, such as a toy's materials.

### Skylanders Imaginators

From Imaginators, a .wua of the Wii U version, it writes every toy its
Collection screen shows, as for SuperChargers: each Sensei (ids 601 to 631),
Creation Crystal (680 to 689, with every casing) and older figure, as
`<id>-<variant>.png`. It also writes its eleven element symbols, Kaos's
included, as white shapes, `element-<name>.png`; the symbol of each battle
class as a white shape, `class-knight.png`, `class-bowslinger.png` and so on,
and `class-kaos.png`; and its badges for a Sensei and an Imaginator as the
game draws them, `class-sensei.png` and `class-imaginator.png`. Its archives
have SuperChargers' names, so the two are told apart by the title id.

### Disney Infinity 1.0

From Disney Infinity 1.0 on the PS3, the game's folder, it writes each
character whole, as its Hall of Heroes shows them, and each power disc with
its frame, as the game shows it when one is put on the base, named by the
number on the toy as Omoio's Infinity Base menu lists it: `<number>.png`,
1000001 for Mr. Incredible, 3000003 on for the round discs and 4000018 on
for the hexagonal ones. A crystal figure, and the glowing Buzz Lightyear,
get their character's picture, as the game has none of its own. Its menus
show no picture of a play set's piece, so the play sets have none, and the
figures that came out after the game have none either. Each picture is cut
to the square around its shape.

### Skylanders Spyro's Adventure on the Wii

A Wii disc is encrypted, so the Wii version is read from a copy of the
game's files that Dolphin's own tool makes, `DolphinTool extract -g`: the
`DATA` folder it writes, or the folder above it. Of the game's files only
`files/misc/PvP_MainControl.arc`, `files/permanent/global.bld` and the
magic items' archives in `files/item` are read, so a copy of just those
does as well. It writes the same pictures as the PS3 version: each
Skylander whole, as its versus screen shows them, set in a square and
shrunk to 256 pixels, and the eight element symbols as white shapes, each
cut to the square around its shape. It also writes every magic item (ids
200 to 207) and adventure pack (300 to 303) as the game shows them on
screen, each cut to the square around its shape. The game has no bigger
picture of them than these, 64 pixels square.

### LEGO Dimensions

From LEGO Dimensions, the PS3 game's folder, it writes the picture of each
minifigure and vehicle its character wheel shows, as `<number>.png` with
the number on the toy: a minifigure's from 1, each of a vehicle's three
builds from 1000. The numbers are the game's own, from its list of its
toys, and the same as Cemu's and RPCS3's. A picture is cut to the square
around its shape, 128 pixels at most, the size the game keeps it at. The
2015 disc numbers 44 minifigures and 144 vehicle builds, and also has
pictures of Harry Potter, Hermione Granger and Lord Vortech, which are
written by their numbers in Cemu's list.

## Build

Needs Rust.

```
cargo test
cargo build --release
```

## Licence

Not decided yet.

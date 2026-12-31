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
omoio-portraits pictures <game.wua or game folder> <folder> [<language>]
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

A picture that is damaged in the game's files is left out, and the others are
written. Each one is named before `done`, on a line of its own,
`skipped <name> <why>`: the name its file would have had, without `.png`, and
a sentence. Where even whose picture it is doesn't read, it is the name or
the place the game gives it. When none of the pictures read, it stops with an
error, as it does when the archive most of them are in doesn't open.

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

### Upgrades

From Spyro's Adventure on the Wii, Giants on the PS3 and Trap Team,
`pictures` also writes what each character's upgrades are, as the game's own
upgrade menu shows them: `upgrades.json`, and an icon for each in the folder
`upgrades`. Trap Team knows the older figures too, swappers included, so its
file has them all. The texts are in `<language>`, one of `en`, `fr`, `de`,
`es`, `it`, `nl`, `da`, `sv`, `no`, `fi`, `pt` and `es-mx`, or in English
when none is given or the game doesn't have it. Spyro's Adventure on the Wii
has the first six.

```json
{"version":1,"characters":[
{"id":9999,"language":"en",
 "paths":[{"name":"First path","description":"What it is about"},
          {"name":"Second path","description":"What it is about"}],
 "upgrades":[
  {"kind":"basic","order":1,"name":"A name","description":"Press {attack1} to do it",
   "price":500,"icon":"upgrades/9999-1.png"},
  {"kind":"path","path":2,"order":1,"name":"...","description":"...","price":1700,"icon":"..."},
  {"kind":"soul_gem","order":1,"name":"...","description":"...","price":4000,"icon":"..."},
  {"kind":"wow_pow","year":2012,"order":1,"name":"...","description":"...","price":5000,"icon":"..."}]}
]}
```

- `version` is the format's. It goes up only when a program that reads the
  old one would get the new one wrong. New fields may come without that.
- `id` is the figure's number, the same for every variant. A swapper's top
  and bottom are a character each. Dark Spyro and the first Legendary
  figures have numbers of their own, and are there with the plain figure's
  upgrades and icons.
- `kind` is `basic`, `path`, `soul_gem` or `wow_pow`, and `order` the
  upgrade's place among its kind, on its own path for `path`, from 1. A
  character has four basic upgrades and three on each path, half a swapper
  three and two.
- `path` is 1 or 2, as in `paths`. A figure keeps the path it took as one
  bit: 0 is path 1 and 1 is path 2.
- `year` is the year of the figures that have the Wow Pow: 2012 for those
  Giants made, 2013 SWAP Force's and 2014 Trap Team's.
- `price` is the game's own in gold, before any discount. It is left out
  when the game's list of prices isn't in the copy.
- `icon` is the picture's path from the folder, up to 192 pixels wide. It is
  left out when the game has none, as for two of Trap Team's Wow Pows, or one
  that doesn't read. More than one character can have the same.
- `{attack1}`, `{attack2}`, `{attack3}` and `{jump}` in a text are the
  controller's buttons. A text may have several lines.

A character that doesn't read whole isn't in the file. A copy without the
characters' files, those in `character` and, for the prices,
`permanent/global.bld`, gives the pictures and no `upgrades.json`. The
number after `done` counts the figures' pictures only. Trap Team on the
Wii U is read the same way as on the PS3, but that hasn't been tried with a
real copy. The other games' upgrades aren't read yet.

### Hats

From the same three games, and from SWAP Force, SuperChargers and Imaginators,
`pictures` writes what each hat does for the Skylander wearing it, `hats.json`.
The names are in the language asked for, or in English.

```json
{"version":1,"language":"en","hats":[
{"id":999,"name":"A hat","bonuses":[{"stat":"armor","amount":5},{"stat":"speed","amount":2}]}
]}
```

- `version` is the format's, as for the upgrades.
- `id` is the hat's number as a figure keeps it.
- `name` is the game's own. Trap Team calls a few of the older hats something
  else than the game they came from.
- `stat` is `critical`, `armor`, `speed` or `elemental`, always in that order
  and whatever the language, and `amount` what the hat adds to it. A hat that
  adds nothing has no bonuses.
- `more`, of the same shape, is only in SWAP Force's, SuperChargers' and
  Imaginators' files, for the hats that add to a stat the other games' don't:
  `health`, or `critical_damage`, how much harder a critical hit is. `bonuses`
  is left out for a hat that adds only to those, so what another game says it
  adds isn't taken away.
- `where`, only in SWAP Force's file, is the game's own sentence on where the
  hat is found: its level, its shop or what to do for it. It is left out for a
  hat the game has none for in that language, as one has in German.

In Spyro's Adventure, Giants and Trap Team the numbers are the ones the game
adds up, from its start-up script. For a few hats its shop says something else. The hats are read from
two files, `permanent/global.bld` and `character/init_setup.bld`, which on
the Wii is `misc/Init_Setup.bld`. A copy without them, or whose hats don't
read, gives the pictures and no `hats.json`. Spyro's Adventure on the Wii has
45 hats, Giants 89 and Trap Team 242, those of the games before it among
them. Trap Team on the Wii U is read the same way as on the PS3, but that
hasn't been tried with a real copy.

It also writes a picture of each of those hats, `hats/<id>.png`: 256 pixels
square, the hat in the middle on a clear ground. The games have a flat
picture of only the hats their shops sell, 52 in Giants and 72 in Trap Team,
so the pictures are drawn here, from the hat's own model and the pictures on
it, all from the same side and in the same light. The one hat without a
model, Trap Team's Storm Hat, which is a cloud of particles, gets its shop's
picture, on a round ground. The models are in `outfit/hat_<place>.bld` in
Giants and Trap Team, a file for each hat, and in `permanent/global.bld` in
Spyro's Adventure. The place is where the hat's name is in the game's own
list of them, and the file has to say the same, so a hat never gets another
one's picture.

A hat whose model doesn't read is named with the damaged pictures, as
`skipped hats/<id> <why>`, and when none of them read, one line,
`skipped hats <why>`, says so. The hats' pictures aren't counted in
`done <written>`, as the upgrades' icons aren't. A copy without the models
gives `hats.json` and no pictures of the hats. Trap Team on the Wii U may keep
its models another way, which hasn't been seen.

SWAP Force has 147 hats: Giants' and Spyro's Adventure's, and its own. The
list of them is text, `data/collectibletrackers.igx` in
`archives/permanent.pak`, with a file beside it for each language, and it
names the hat's number and the archive with its model,
`archives/<file>_hatdata.pak`. All 147 are drawn. It was worked out from the
Wii U version, 31 December 2026. The PS3 version keeps its archives the same
way, but its hats haven't been tried with a real copy: if its models or
pictures are laid out otherwise, they are named as skipped.

SuperChargers and Imaginators have the same 266 hats figures can wear, those
of the older games among them, by the same numbers, and each adds the same in
both. They are in the game's own list of what can be collected,
`LooseData/CollectibleTrackers.igz` in `archives/permanent.pak`, with what
each adds, and their names in the language files beside it. Each hat's model
is in an archive of its own that the list names, `archives/<file>.pak`, and
is drawn the same way, with a part that moves where it starts. The Storm Hat,
the cloud of particles, gets the flat picture SuperChargers' menus have of
it, 96 pixels square, from `archives/CollectibleTrackerIcons.pak`. In
Imaginators it has no picture and is named as skipped. The headgear
Imaginators has for created characters isn't read, as no figure keeps a
number for it. This was worked out from the games' files, 30 and 31 December
2026.

### Trinkets and Legendary Treasures

From Trap Team `pictures` writes its 33 trinkets, `trinkets.json`, and from
Giants, SWAP Force, Trap Team and SuperChargers the Legendary Treasures,
`treasures.json`: 16, 48, 21 and 60. In Giants they are parts for the
player's ship. The two files have the same shape, and the names are in the
language asked for, or in English.

```json
{"version":1,"language":"en","treasures":[
{"id":999,"name":"A treasure","level":"A level"},
{"id":4294967295,"name":"Another","where":"The game's own sentence","adds":[{"stat":"luck","amount":15}],"price":900,"rank":37}
]}
```

- `version` is the format's, as for the upgrades.
- `id` is a trinket's place in the game's own list, from 0. A treasure of Trap
  Team has the number of its level, 300 to 327, with gaps. The parts of
  Giants' ship are 0 to 15: engines, mastheads, paint and roofs, four of each.
  SWAP Force and SuperChargers don't number theirs, so the `id` is the 32-bit
  FNV-1a hash of the name the game's list has for it, in small letters. It is
  the same in every language.
- `name` is the game's own.
- `level`, in Giants and Trap Team, is the level it is found in, by the game's
  name for it.
- `where` is SWAP Force's own sentence on where it is found.
- `adds` is what SWAP Force's treasures add while they are on show, in the
  hats' stats and these: `luck`, `gold`, `experience`, `pickup_range`, `food`,
  `ranged_armor`, `melee_armor`, `elemental_strength`, `elemental_armor`,
  `elemental_luck` and `elemental_food`.
- `price` in gold and `rank`, the Portal Master rank it takes, are only for
  the 17 SWAP Force's shop sells. The game has a price for things that lie in
  a level too, which nobody pays, so it isn't written.

All but `id` and `name` are left out when the game doesn't say or they don't
read, never written as 0.

Each has a picture, `trinkets/<id>.png` or `treasures/<id>.png`, square on a
clear ground. Giants' are the ones its own list of the parts shows. Trap Team's
are drawn from their models, as the hats are, except two trinkets that get the
shop's picture on its round ground: Ullysses Uniclops and the Elemental Opal,
whose colours the models don't have. The stones of the Elemental Radiant and
the Elemental Diamond take the colour of the wearer's element in the game, and
are grey here. Batterson's Bubble changes colour and has the first of its five.
SWAP Force and SuperChargers have flat pictures, written at the size the game
keeps them: 160 and 120 pixels, and one of 356.

The files read are `permanent/global.bld` in Giants and Trap Team,
`outfit/bauble_<id>.bld`, `item/levelcollectablestream_lt_<id>.bld` and two
of `misc/storeitem_bauble_<id>.arc` in Trap Team, and
`level/level_hub_2_stage_1.bld` in Giants. SWAP Force's and SuperChargers' lists
are in `archives/permanent.pak` and the files beside it for each language, and
their pictures in `archives/CollectibleIcons.pak` and
`archives/CollectibleTrackerIcons.pak`. A copy without some of them gives the
rest. A picture that doesn't read is named as skipped, as the hats' are, and
they aren't counted in `done <written>` either. A treasure of Trap Team whose
file is damaged has no name to be listed by, and is named as skipped too.

It was worked out from Giants and Trap Team on the PS3 and SWAP Force and
SuperChargers on the Wii U. Trap Team on the Wii U and the other two on the PS3
are read the same way, but that hasn't been tried with a real copy. What a
player has found is in the save, which this program doesn't read.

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
`files/misc/PvP_MainControl.arc`, `files/permanent/global.bld`, the
magic items' archives in `files/item`, for the upgrades `files/character`
and for the hats `files/misc/Init_Setup.bld` are read, so a copy of just those does as well. It writes the same pictures as the PS3 version: each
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

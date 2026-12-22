# Art

These are the pictures in Fifth's character maker: one for each class (12), species (9), background (4) and feat (13) of SRD 5.2.1. There are 38 in all, 480 by 288 pixels, in WebP, and 333,048 bytes together, about 9 KB each, so a phone can fetch a few at a time as the cards scroll into view.

The feats are the four origin feats, with one picture for Magic Initiate whichever list it takes, and the general feats: Ability Score Improvement, Grappler and the seven Epic Boons, one picture each whichever score it raises (`feat_<KEY>.webp`, with its `image_focus` in `character/general_feats.csv`).

A definition names its picture with `image` (see [Definitions](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/dsl/definitions.md) in Charming's language). The character maker draws it on each option, and the sheet draws it beside the value it names.

## How they were made

They were made from `prompts.json` with MOSS Image on a local ComfyUI, by Charming's [`scripts/card-art.py`](https://github.com/charming-rpg/charming-rpg/blob/trunk/scripts/card-art.py), which made the card art of its game Kinetic Campus the same way. The same prompts and seeds give the same pictures, which the script scales and writes as WebP beside the prompts. Each was chosen by eye from four seeds, on a contact sheet, and the seed kept is each card's `seed`. The feat pictures were made the same way in December 2026, from consecutive seeds, with ComfyUI started with `--bf16-text-enc --bf16-vae` on an AMD GPU.

To avoid copying anyone's work:

* The style is an original gouache storybook look, one clear subject on a plain painted background
* Prompts name no artist, title, game or franchise, and no trademarked creature
* The negative prompt turns away text, logos, crests, brands and fan art
* Most figures are seen from behind or far off, and none is anyone's character

## Licence

These pictures are dedicated to the public domain under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) (the legal code is `LICENSE-CC0` at the root of Fifth's repository), unlike the rest of Fifth, which is CC BY 4.0. Pictures made by a model may carry no copyright in some countries; CC0 says plainly that nobody needs to ask. MOSS Image is Apache-2.0, which puts no conditions on what is made with it (see Licences in Charming's [study of tile sets](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/STUDY_TILESETS.md)).

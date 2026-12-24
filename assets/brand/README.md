# Colony brand assets

The mark is a planet and the crescents of light on the rings of the colony around it.
The gold dots are the garden domes on the rings. The planet is the one of the
[organisation page](https://github.com/Project-Colony), seen from the same side and
reduced to flat shapes. They are in `world.json`.

| File | Use |
|---|---|
| `colony-icon.svg` | the icon on its dark tile, 64 px and above |
| `colony-icon-small.svg` | the same with fewer and thicker shapes, below 64 px |
| `colony-mark.svg`, `colony-mark-light.svg` | the mark alone, for dark and for light backgrounds |
| `colony-mark-mono.svg` | the mark in white only |
| `colony-logo.svg`, `colony-logo-light.svg` | the mark and the name, for dark and for light backgrounds |

`draw.py` writes all of them, the two logos of the README in `png/`, and the
application icon in `../icons/`. `icon.png` is what the AUR package installs and what
the window shows. `icon.ico` goes into the Windows program.

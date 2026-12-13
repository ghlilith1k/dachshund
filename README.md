# Dachshund
<table>
  <tr>
    <td>
      <b>
        a minimal CLI file manager written in Rust.
        Copyright (C) 2026 ghlilith1k.
        GNU/GPLv2 only.
      </b>
    </td>
    <td>
      <img src="assets/preview.png" width="1">
    </td>
  </tr>
</table>

# Description

Dachshund is a terminal-first utility for managing files on your computer, think of it as a file explorer but with it's own terminal interface.

**bugs are expected, please report them in the "issues" tab**

# How to Install:

    sudo make

# Usage:

    dachshund

- quit        (q):       terminates the program.
- help        (h):       prints this message.
- up arrow:   (↑):       select top entry.
- down arrow: (↓):       select bottom entry.
- Return:     (Enter):   interact with entry.
- escape:     (Esc):     go back.
- create:     (c):       create file/directory.
- rename:     (r):       rename file/directory.
- delete:     (d):       delete file/directory.

# About

**note: dachshund has only been tested on GNU/linux, stability/full functionality and compilation on other OSes is not guaranteed.**

**some info might be inaccurate since the project is still in heavy shaping**

- current version: v0.0.1-alpha
- current stable: none
- total lines of code: not tracked
- for future releases: see "Dev Notes"

# Dev Notes / Known Issues

- finish terminal redrawing api implementation
- implement config system
- add a pretty menu
- add logo
- finish input imlementation

# Changelog

## starting release: dachshund v0.0.1-alpha - packaging scheduled for tomorrow

- implemented basic input handling
- implemented basic terminal redrawing flux
- implemented entries discovery
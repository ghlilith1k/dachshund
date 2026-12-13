/*

 drawingapi.rs - v0.0.1-alpha

 Dachshund, a minimal CLI file manager written in Rust.
 Copyright (C) 2026 ghlilith1k

 This program is free software; you can redistribute it and/or modify
 it under the terms of the GNU General Public License as published by
 the Free Software Foundation; version 2 of the License only.

 This program is distributed in the hope that it will be useful,
 but WITHOUT ANY WARRANTY; without even the implied warranty of
 MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 GNU General Public License for more details.

 You should have received a copy of the GNU General Public License along
 with this program; if not, write to the Free Software Foundation, Inc.,
 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.

*/

/* dependencies */
use std::{

    env

};

/* terminal drawing */
pub fn terminal_draw(entry_type: &str, entries: Vec<String>, /* action: &str */) {

    /* prints all directories */
    for entry in entries {

        /* if the vector is a directories vector, then prints entries as blue */
        if entry_type == "directories" {
            
            println!("      \x1b[34m{}\x1b[0m\r\n", entry)
        
        }
        
        /* if the vector is a files vector, then prints entries underlined */
        else {
            
            println!("      \x1b[4m{}\x1b[0m\r\n", entry)

        }

    }

}
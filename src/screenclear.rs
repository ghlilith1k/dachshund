/*

 screenclear.rs - v0.0.1-alpha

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
use clearscreen::ClearScreen;

/* screen clearing */
pub fn clear_screen() {
    
    /* clears the screen */
    match clearscreen::clear() {
        
        /* do nothing if it succseeds */
        Ok(_) => {}
    
        /* print error and exits if it fails */
        Err(error) => {
            
            println!("couldn't clear screen: {}", error);
            return
        
        }

    }
}